//! Saved views of the view builder (EX-D11): a name, the view and the
//! address of its filters, kept in the catalog (kind `VIEW`) of the project
//! file and journalled. Every user who reads the dashboards sees them, and saves
//! views except the auditor; a view is changed or removed by its author or the group
//! administrator. Sharing (§12) and exports (§14) come in later phases.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::consolidation::dashboard::{validate_spec, ViewSpec};
use crate::project::time::iso8601;
use crate::security::permissions::Role;

const KIND: &str = "VIEW";
pub const MAX_VIEW_NAME: usize = 60;
pub const MAX_VIEWS: usize = 200;
const MAX_FILTERS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SavedView {
    /// `V0001`…; empty in a request for a new view.
    pub id: String,
    pub name: String,
    pub spec: ViewSpec,
    /// Address parameters of the filters (short names: `p`, `per`, `ref`…).
    pub filters: BTreeMap<String, String>,
    pub author: String,
    pub author_name: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SaveViewRequest {
    /// `None`: a new view.
    pub id: Option<String>,
    pub name: String,
    pub spec: ViewSpec,
    pub filters: BTreeMap<String, String>,
}

fn clean_name(name: &str) -> Result<String, &'static str> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err("views.errors.nameEmpty");
    }
    if name.chars().count() > MAX_VIEW_NAME {
        return Err("views.errors.nameLength");
    }
    if name.chars().any(|c| c.is_control() || c == '<' || c == '>') {
        return Err("views.errors.nameChars");
    }
    Ok(name)
}

/// Filters are short address parameters with plain values.
fn filters_ok(filters: &BTreeMap<String, String>) -> bool {
    filters.len() <= MAX_FILTERS
        && filters.iter().all(|(k, v)| {
            !k.is_empty()
                && k.len() <= 8
                && k.chars().all(|c| c.is_ascii_alphanumeric())
                && v.len() <= 40
                && v.chars().all(|c| c.is_ascii_alphanumeric() || "_:-".contains(c))
        })
}

fn id_ok(id: &str) -> bool {
    id.len() == 5 && id.starts_with('V') && id[1..].chars().all(|c| c.is_ascii_digit())
}

impl ProjectService {
    fn load_views(&self) -> ServiceResult<Vec<SavedView>> {
        let mut views: Vec<SavedView> = self
            .repo
            .catalog(KIND)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<SavedView>(j).ok())
            .collect();
        views.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then(a.id.cmp(&b.id))
        });
        Ok(views)
    }

    /// Saved views (every user who reads the dashboards).
    pub fn list_views(&mut self, now_ms: i64) -> ServiceResult<Vec<SavedView>> {
        self.view_scope(now_ms)?;
        self.load_views()
    }

    /// Creates or renames and replaces a view.
    pub fn save_view(&mut self, req: SaveViewRequest, now_ms: i64) -> ServiceResult<SavedView> {
        self.view_scope(now_ms)?;
        let user = self.guard(now_ms, false)?;
        // The auditor reads only (PRD §13.1).
        if user.role == Role::Auditor {
            return Err(super::forbidden());
        }
        let name = clean_name(&req.name).map_err(|k| err("INVALID_INPUT", k))?;
        validate_spec(&req.spec)?;
        if !filters_ok(&req.filters) {
            return Err(err("INVALID_INPUT", "views.errors.filters"));
        }
        let views = self.load_views()?;
        let before = match &req.id {
            Some(id) => {
                let v = views
                    .iter()
                    .find(|v| &v.id == id && id_ok(id))
                    .cloned()
                    .ok_or_else(|| err("NOT_FOUND", "views.errors.notFound"))?;
                if v.author != user.login && user.role != Role::GroupAdmin {
                    return Err(super::forbidden());
                }
                Some(v)
            }
            None => {
                if views.len() >= MAX_VIEWS {
                    return Err(err("INVALID_INPUT", "views.errors.tooMany"));
                }
                None
            }
        };
        let id = match &before {
            Some(v) => v.id.clone(),
            None => {
                let next = views
                    .iter()
                    .filter_map(|v| v.id.get(1..)?.parse::<u32>().ok())
                    .max()
                    .unwrap_or(0)
                    + 1;
                format!("V{next:04}")
            }
        };
        if !id_ok(&id) {
            return Err(err("INVALID_INPUT", "views.errors.tooMany"));
        }
        let view = SavedView {
            id: id.clone(),
            name,
            spec: req.spec,
            filters: req.filters,
            author: before.as_ref().map_or(user.login.clone(), |v| v.author.clone()),
            author_name: before
                .as_ref()
                .map_or(user.display_name.clone(), |v| v.author_name.clone()),
            updated_at: iso8601(now_ms),
        };
        let json = serde_json::to_string(&view).map_err(|e| err_internal(&e))?;
        self.repo.put_catalog(KIND, &id, 0, &json).map_err(store)?;
        self.audit(now_ms, "VIEW_SAVED", "view", &id, before.as_ref(), Some(&view))?;
        Ok(view)
    }

    /// Removes a view (its author or the group administrator).
    pub fn delete_view(&mut self, id: String, now_ms: i64) -> ServiceResult<()> {
        self.view_scope(now_ms)?;
        let user = self.guard(now_ms, false)?;
        let before = self
            .load_views()?
            .into_iter()
            .find(|v| v.id == id)
            .ok_or_else(|| err("NOT_FOUND", "views.errors.notFound"))?;
        if before.author != user.login && user.role != Role::GroupAdmin {
            return Err(super::forbidden());
        }
        self.repo.delete_catalog(KIND, &id).map_err(store)?;
        self.audit(
            now_ms,
            "VIEW_DELETED",
            "view",
            &id,
            Some(&before),
            None::<&SavedView>,
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_plain() {
        assert_eq!(clean_name("  Charges   par BU "), Ok("Charges par BU".into()));
        assert_eq!(clean_name(" "), Err("views.errors.nameEmpty"));
        assert_eq!(clean_name("<b>x</b>"), Err("views.errors.nameChars"));
        assert_eq!(clean_name(&"é".repeat(61)), Err("views.errors.nameLength"));
    }

    #[test]
    fn filters_are_short_plain_parameters() {
        let f = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect()
        };
        assert!(filters_ok(&f(&[
            ("p", "E:UA"),
            ("per", "YEAR"),
            ("m", "2026-12")
        ])));
        assert!(!filters_ok(&f(&[("p", "E:UA<script>")])));
        assert!(!filters_ok(&f(&[("p&x", "1")])));
        assert!(id_ok("V0012") && !id_ok("V12") && !id_ok("X0001"));
    }
}
