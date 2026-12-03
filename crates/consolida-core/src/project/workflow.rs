//! Version workflow (PRD EX-V02, EX-V03, EX-A04): statuses by entity,
//! transitions, locking rules and comments. Pure rules; the service stores
//! and journals.
//!
//! Decisions of the owner (03/12/2026): an entity is validated only once
//! every account whose year-to-date variance against the reference version
//! is above its threshold carries a comment; a version is locked only when
//! every entity with data is validated; unlocking needs a reason and gives
//! the version back as validated.

use serde::{Deserialize, Serialize};

use super::settings::Version;

pub const DRAFT: &str = "BROUILLON";
pub const SUBMITTED: &str = "SOUMIS";
pub const VALIDATED: &str = "VALIDE";
pub const LOCKED: &str = "VERROUILLE";

/// Longest comment, in characters.
pub const MAX_COMMENT_LEN: usize = 2_000;
/// Shortest unlock reason, in characters.
pub const MIN_REASON_LEN: usize = 5;

fn rank(status: &str) -> u8 {
    match status {
        SUBMITTED => 1,
        VALIDATED => 2,
        LOCKED => 3,
        _ => 0,
    }
}

/// Status of an entity in a version (absent: draft).
pub fn entity_status<'a>(v: &'a Version, entity: &str) -> &'a str {
    if v.locked {
        return LOCKED;
    }
    v.statuses.get(entity).map_or(DRAFT, String::as_str)
}

/// Status of a version: locked, else the least advanced of its entities
/// with data (draft when it has none).
pub fn version_status(v: &Version, entities_with_data: &[String]) -> String {
    if v.locked {
        return LOCKED.into();
    }
    entities_with_data
        .iter()
        .map(|e| entity_status(v, e))
        .min_by_key(|s| rank(s))
        .unwrap_or(DRAFT)
        .to_owned()
}

/// Action on the status of an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum StatusAction {
    /// Draft → submitted (entity controller and above).
    Submit,
    /// Submitted → validated (group roles).
    Validate,
    /// Submitted or validated → draft, sent back for correction (group roles).
    Reject,
}

/// Next status, or the message key of the refusal.
pub fn transition(current: &str, action: StatusAction) -> Result<&'static str, &'static str> {
    match (current, action) {
        (LOCKED, _) => Err("workflow.errors.locked"),
        (DRAFT, StatusAction::Submit) => Ok(SUBMITTED),
        (SUBMITTED, StatusAction::Validate) => Ok(VALIDATED),
        (SUBMITTED | VALIDATED, StatusAction::Reject) => Ok(DRAFT),
        _ => Err("workflow.errors.transition"),
    }
}

/// Version compared with `v` for the mandatory comments: the one set on
/// the version, else the initial budget of the same fiscal year for
/// actuals, landings and revised budgets; none for budgets and scenarios.
pub fn reference_of<'a>(v: &'a Version, versions: &'a [Version]) -> Option<&'a Version> {
    if let Some(code) = &v.reference {
        return versions.iter().find(|x| &x.code == code && x.code != v.code);
    }
    if !matches!(v.kind.as_str(), "REALISE" | "ATTERRISSAGE" | "BUDGET_REVISE") {
        return None;
    }
    versions
        .iter()
        .find(|x| x.kind == "BUDGET_INITIAL" && x.fiscal_year == v.fiscal_year)
}

/// A version can be locked once every entity with data is validated.
pub fn can_lock(v: &Version, entities_with_data: &[String]) -> Result<(), &'static str> {
    if v.locked {
        return Err("workflow.errors.alreadyLocked");
    }
    if entities_with_data
        .iter()
        .any(|e| entity_status(v, e) != VALIDATED)
    {
        return Err("workflow.errors.notValidated");
    }
    Ok(())
}

/// First and last months of a fiscal year (`AAAA-MM`): a year starting in
/// September 2026 is fiscal year 2027.
pub fn fiscal_range(fiscal_year: i32, start_month: u32) -> (String, String) {
    if !(2..=12).contains(&start_month) {
        return (format!("{fiscal_year:04}-01"), format!("{fiscal_year:04}-12"));
    }
    (
        format!("{:04}-{start_month:02}", fiscal_year - 1),
        format!("{fiscal_year:04}-{:02}", start_month - 1),
    )
}

/// A comment on a cell (EX-A04): account × entity (× BU × month) × version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Comment {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub id: i64,
    pub version: String,
    pub entity: String,
    pub bu: Option<String>,
    pub account: String,
    pub period: Option<String>,
    /// Thread root, for a reply.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub parent: Option<i64>,
    pub author: String,
    pub author_name: String,
    pub created_at: String,
    pub body: String,
    /// Shown on the summary page for the management (EX-A05).
    pub key_message: bool,
    /// `OPEN` or `RESOLVED` (thread roots).
    pub status: String,
}

/// What the interface sends to add a comment or a reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NewComment {
    pub version: String,
    pub entity: String,
    pub bu: Option<String>,
    pub account: String,
    pub period: Option<String>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub parent: Option<i64>,
    pub body: String,
    pub key_message: bool,
}

/// Trims the body and checks its length; returns the message key on refusal.
pub fn clean_body(body: &str) -> Result<String, &'static str> {
    let body = body.trim();
    if body.is_empty() {
        return Err("comments.errors.empty");
    }
    if body.chars().count() > MAX_COMMENT_LEN {
        return Err("comments.errors.tooLong");
    }
    Ok(body.to_owned())
}

/// Accounts above their threshold that have no comment yet.
pub fn missing_comments(
    over_threshold: &[String],
    comments: &[Comment],
    version: &str,
    entity: &str,
) -> Vec<String> {
    over_threshold
        .iter()
        .filter(|a| {
            !comments
                .iter()
                .any(|c| c.version == version && c.entity == entity && &c.account == *a)
        })
        .cloned()
        .collect()
}

/// State of an entity in a version, as shown by the interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct EntityState {
    pub entity: String,
    pub status: String,
    pub has_data: bool,
}

/// A version with its workflow state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct VersionState {
    pub version: Version,
    pub status: String,
    /// Version used for the mandatory comments.
    pub reference: Option<String>,
    pub entities: Vec<EntityState>,
}

/// Request to change the status of an entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatusRequest {
    pub version: String,
    pub entity: String,
    pub action: StatusAction,
}

/// Request to duplicate a version (EX-V03).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DuplicateRequest {
    pub source: String,
    pub code: String,
    pub label: String,
    pub kind: String,
}

/// Accounts that block the validation of an entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PendingComments {
    pub version: String,
    pub entity: String,
    pub reference: Option<String>,
    /// First and last months compared (year to date).
    pub from: String,
    pub to: String,
    pub accounts: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn version(code: &str, kind: &str, year: i32) -> Version {
        Version {
            code: code.into(),
            kind: kind.into(),
            label: code.into(),
            fiscal_year: year,
            locked: false,
            fx_rate_type: None,
            reference: None,
            statuses: BTreeMap::new(),
        }
    }

    #[test]
    fn the_status_goes_draft_submitted_validated() {
        assert_eq!(transition(DRAFT, StatusAction::Submit), Ok(SUBMITTED));
        assert_eq!(transition(SUBMITTED, StatusAction::Validate), Ok(VALIDATED));
        assert_eq!(transition(VALIDATED, StatusAction::Reject), Ok(DRAFT));
        assert_eq!(
            transition(DRAFT, StatusAction::Validate),
            Err("workflow.errors.transition")
        );
        assert_eq!(
            transition(VALIDATED, StatusAction::Submit),
            Err("workflow.errors.transition")
        );
        assert_eq!(
            transition(LOCKED, StatusAction::Reject),
            Err("workflow.errors.locked")
        );
    }

    #[test]
    fn the_version_status_is_its_least_advanced_entity() {
        let mut v = version("R", "REALISE", 2027);
        let with_data = vec!["UA".to_owned(), "CC".to_owned()];
        assert_eq!(version_status(&v, &with_data), DRAFT);
        v.statuses.insert("UA".into(), VALIDATED.into());
        v.statuses.insert("CC".into(), SUBMITTED.into());
        assert_eq!(version_status(&v, &with_data), SUBMITTED);
        assert_eq!(can_lock(&v, &with_data), Err("workflow.errors.notValidated"));
        v.statuses.insert("CC".into(), VALIDATED.into());
        assert_eq!(can_lock(&v, &with_data), Ok(()));
        v.locked = true;
        assert_eq!(version_status(&v, &with_data), LOCKED);
        assert_eq!(entity_status(&v, "UA"), LOCKED);
        assert_eq!(can_lock(&v, &with_data), Err("workflow.errors.alreadyLocked"));
    }

    #[test]
    fn actuals_are_compared_with_the_initial_budget_of_their_year() {
        let versions = vec![
            version("B26", "BUDGET_INITIAL", 2026),
            version("B27", "BUDGET_INITIAL", 2027),
            version("R27", "REALISE", 2027),
            version("S27", "SCENARIO", 2027),
        ];
        assert_eq!(
            reference_of(&versions[2], &versions).map(|v| v.code.as_str()),
            Some("B27")
        );
        assert_eq!(reference_of(&versions[1], &versions), None);
        assert_eq!(reference_of(&versions[3], &versions), None);
        let mut scenario = versions[3].clone();
        scenario.reference = Some("B26".into());
        assert_eq!(
            reference_of(&scenario, &versions).map(|v| v.code.as_str()),
            Some("B26")
        );
    }

    #[test]
    fn a_fiscal_year_ends_in_its_own_year() {
        assert_eq!(fiscal_range(2027, 9), ("2026-09".into(), "2027-08".into()));
        assert_eq!(fiscal_range(2027, 1), ("2027-01".into(), "2027-12".into()));
        assert_eq!(fiscal_range(2027, 7), ("2026-07".into(), "2027-06".into()));
    }

    #[test]
    fn comments_are_trimmed_and_bounded() {
        assert_eq!(clean_body("  Écart expliqué  "), Ok("Écart expliqué".into()));
        assert_eq!(clean_body("   "), Err("comments.errors.empty"));
        assert_eq!(clean_body(&"x".repeat(2_001)), Err("comments.errors.tooLong"));
    }

    #[test]
    fn an_account_with_a_comment_no_longer_blocks() {
        let comment = Comment {
            id: 1,
            version: "R".into(),
            entity: "UA".into(),
            bu: None,
            account: "6131".into(),
            period: None,
            parent: None,
            author: "admin".into(),
            author_name: "Admin".into(),
            created_at: String::new(),
            body: "Loyer indexé".into(),
            key_message: false,
            status: "OPEN".into(),
        };
        let over = vec!["6131".to_owned(), "6171".to_owned()];
        assert_eq!(
            missing_comments(&over, std::slice::from_ref(&comment), "R", "UA"),
            vec!["6171".to_owned()]
        );
        assert_eq!(missing_comments(&over, &[comment], "R", "CC"), over);
    }
}
