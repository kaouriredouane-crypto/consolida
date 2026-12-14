//! Phase 3 acceptance of the version workflow on the demo project:
//! submission, validation blocked by the mandatory comments, locking
//! (journalled refusals), unlocking with a reason, duplication, comments
//! and their permissions.

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::ProjectService;
use super::settings::SettingRecord;
use super::workflow::{
    DuplicateRequest, NewComment, StatusAction, StatusRequest, DRAFT, LOCKED, SUBMITTED, VALIDATED,
};
use crate::consolidation::{ConsolidationMode, ConsolidationRequest, Perimeter};

const T: i64 = 1_798_761_600_000;
const R: &str = "R2027";

fn status(s: &mut ProjectService, entity: &str, action: StatusAction) -> Result<String, String> {
    s.set_entity_status(
        StatusRequest {
            version: R.into(),
            entity: entity.into(),
            action,
        },
        T,
    )
    .map(|v| {
        v.entities
            .iter()
            .find(|e| e.entity == entity)
            .map(|e| e.status.clone())
            .unwrap_or_default()
    })
    .map_err(|e| e.message_key)
}

fn comment(s: &mut ProjectService, entity: &str, account: &str, parent: Option<i64>) -> Result<i64, String> {
    s.add_comment(
        NewComment {
            version: R.into(),
            entity: entity.into(),
            bu: None,
            account: account.into(),
            period: None,
            parent,
            body: "Écart expliqué par le calendrier".into(),
            key_message: false,
        },
        T,
    )
    .map(|c| c.id)
    .map_err(|e| e.message_key)
}

fn with_data(s: &mut ProjectService) -> Vec<String> {
    s.versions_overview(T)
        .unwrap()
        .into_iter()
        .find(|v| v.version.code == R)
        .unwrap()
        .entities
        .into_iter()
        .filter(|e| e.has_data)
        .map(|e| e.entity)
        .collect()
}

/// Comments every blocking account, then validates.
fn validate(s: &mut ProjectService, entity: &str) {
    let pending = s.pending_comments(R, entity, T).unwrap();
    for a in &pending.accounts {
        comment(s, entity, a, None).unwrap();
    }
    assert_eq!(status(s, entity, StatusAction::Validate), Ok(VALIDATED.into()));
}

fn audited(s: &mut ProjectService, action: &str) -> bool {
    s.audit_page(0, 500, T)
        .unwrap()
        .entries
        .iter()
        .any(|e| e.action == action)
}

#[test]
fn an_entity_goes_from_draft_to_validated_with_its_comments() {
    let mut s = open_demo(T).unwrap();
    let entities = with_data(&mut s);
    assert!(entities.contains(&"UA".to_owned()));
    // The entity controller submits its own entity, not another one.
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    assert_eq!(status(&mut s, "UA", StatusAction::Submit), Ok(SUBMITTED.into()));
    let other = entities.iter().find(|e| *e != "UA").unwrap().clone();
    assert_eq!(
        status(&mut s, &other, StatusAction::Submit),
        Err("errors.forbidden".into())
    );
    assert_eq!(
        status(&mut s, "UA", StatusAction::Validate),
        Err("errors.forbidden".into())
    );
    // The group controller validates; UA has no significant variance.
    s.lock(T);
    s.login("cg.groupe", DEMO_PASSWORD, T).unwrap();
    let pending = s.pending_comments(R, "UA", T).unwrap();
    assert_eq!(pending.reference.as_deref(), Some("B2027"));
    assert_eq!(
        (pending.from.as_str(), pending.to.as_str()),
        ("2026-09", "2027-03")
    );
    assert!(pending.accounts.is_empty());
    assert_eq!(status(&mut s, "UA", StatusAction::Validate), Ok(VALIDATED.into()));
    // UB overran its fees year to date: a comment is required first.
    assert_eq!(status(&mut s, "UB", StatusAction::Submit), Ok(SUBMITTED.into()));
    let pending = s.pending_comments(R, "UB", T).unwrap();
    assert_eq!(pending.accounts, ["6136"]);
    assert_eq!(
        status(&mut s, "UB", StatusAction::Validate),
        Err("workflow.errors.missingComments".into())
    );
    validate(&mut s, "UB");
    // The clinic's fiscal year starts in January.
    let cc = s.pending_comments(R, "CC", T).unwrap();
    assert_eq!((cc.from.as_str(), cc.to.as_str()), ("2027-01", "2027-03"));
    assert!(audited(&mut s, "VERSION_VALIDATE"));
    // Sent back for correction.
    assert_eq!(status(&mut s, "UB", StatusAction::Reject), Ok(DRAFT.into()));
}

#[test]
fn a_locked_version_is_immutable_and_unlocks_with_a_reason() {
    let mut s = open_demo(T).unwrap();
    let entities = with_data(&mut s);
    assert_eq!(
        s.lock_version(R, T).map_err(|e| e.message_key),
        Err("workflow.errors.notValidated".into())
    );
    for e in &entities {
        assert_eq!(status(&mut s, e, StatusAction::Submit), Ok(SUBMITTED.into()));
        validate(&mut s, e);
    }
    // Only the group administrator locks.
    s.lock(T);
    s.login("cg.groupe", DEMO_PASSWORD, T).unwrap();
    assert!(s.lock_version(R, T).is_err());
    s.lock(T);
    s.login("admin", DEMO_PASSWORD, T).unwrap();
    let locked = s.lock_version(R, T).unwrap();
    assert_eq!(locked.status, LOCKED);
    // Every write is refused and journalled (CLAUDE.md §6.9).
    let mut v = locked.version.clone();
    v.label = "Modifié".into();
    assert_eq!(
        s.save_setting(SettingRecord::Version(v), T)
            .map_err(|e| e.message_key),
        Err("workflow.errors.locked".into())
    );
    assert_eq!(
        status(&mut s, "UA", StatusAction::Reject),
        Err("workflow.errors.locked".into())
    );
    assert!(audited(&mut s, "DENIED_LOCKED"));
    let batch = s
        .list_imports(T)
        .unwrap()
        .into_iter()
        .find(|b| b.summary.versions.iter().any(|x| x == R))
        .unwrap();
    assert_eq!(
        s.cancel_import(batch.id, T).map_err(|e| e.message_key),
        Err("import.errors.locked".into())
    );
    // Comments still annotate a locked version.
    assert!(comment(&mut s, "UA", "6131", None).is_ok());
    // Unlocking needs a reason and gives the version back as validated.
    assert!(s.unlock_version(R, "ok", T).is_err());
    let back = s
        .unlock_version(R, "Correction d'une écriture de mars", T)
        .unwrap();
    assert_eq!(back.status, VALIDATED);
    assert!(audited(&mut s, "VERSION_UNLOCK"));
}

#[test]
fn a_duplicated_version_carries_the_same_figures() {
    let mut s = open_demo(T).unwrap();
    let copy = s
        .duplicate_version(
            DuplicateRequest {
                source: R.into(),
                code: "s2027".into(),
                label: "Scénario prudent".into(),
                kind: "SCENARIO".into(),
            },
            T,
        )
        .unwrap();
    assert_eq!(copy.version.code, "S2027");
    assert_eq!(copy.status, DRAFT);
    let cube = s
        .consolidate(
            ConsolidationRequest {
                perimeter: Perimeter::Holding,
                from: "2026-09".into(),
                to: "2027-08".into(),
                versions: vec![R.into(), "S2027".into()],
                mode: ConsolidationMode::Consolidated,
                allocation: false,
                dims: vec![],
                align_to: None,
            },
            T,
        )
        .unwrap();
    assert_eq!(cube.totals[0], cube.totals[1]);
    assert!(audited(&mut s, "VERSION_DUPLICATE"));
}

#[test]
fn the_direction_replies_and_the_controller_sees_its_entity() {
    let mut s = open_demo(T).unwrap();
    let ua = comment(&mut s, "UA", "6131", None).unwrap();
    let other = with_data(&mut s).into_iter().find(|e| e != "UA").unwrap();
    comment(&mut s, &other, "6131", None).unwrap();
    s.set_key_message(ua, true, T).unwrap();
    s.lock(T);
    s.login("direction", DEMO_PASSWORD, T).unwrap();
    assert_eq!(
        comment(&mut s, "UA", "6131", None),
        Err("comments.errors.replyOnly".into())
    );
    let reply = comment(&mut s, "UA", "6131", Some(ua)).unwrap();
    assert!(s.set_comment_resolved(ua, true, T).is_err());
    s.lock(T);
    s.login("auditeur", DEMO_PASSWORD, T).unwrap();
    assert_eq!(
        comment(&mut s, "UA", "6131", Some(ua)),
        Err("errors.forbidden".into())
    );
    assert_eq!(s.list_comments(Some(R.into()), T).unwrap().len(), 3);
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    let seen = s.list_comments(None, T).unwrap();
    assert_eq!(seen.iter().map(|c| c.id).collect::<Vec<_>>(), [ua, reply]);
    assert!(seen[0].key_message);
    assert!(!seen[1].key_message);
    assert!(s.set_comment_resolved(ua, true, T).is_ok());
}
