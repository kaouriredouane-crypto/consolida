//! Hypotheses of the teaching budget changed in the application (EX-PE71)
//! and switch of a program to the nominative method (EX-PE02).
//!
//! The journal records which parts changed and their size, never the
//! salaries or rates themselves (law 09-08).

use serde::{Deserialize, Serialize};

use super::pedagogy_ops::{key, PedagogyRecord};
use super::{err, ProjectService, ServiceResult};
use crate::pedagogy::blank::blank_stat;
use crate::pedagogy::nominal::NomModel;
use crate::pedagogy::stat::StatModel;
use crate::pedagogy::switch::{nominal_from_stat, SwitchReport};
use crate::pedagogy::validate::{check_nominal, check_stat};
use crate::pedagogy::workbook::WorkbookKind;
use crate::project::time::iso8601;
use crate::security::permissions::{allowed, Permission, Target};

/// Raw hypotheses of a method, for the editors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogyModelView {
    pub kind: WorkbookKind,
    pub can_edit: bool,
    pub stat: Option<StatModel>,
    pub nominal: Option<NomModel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogyUpdateRequest {
    pub kind: WorkbookKind,
    /// The whole model of the method, as changed in the editors.
    pub stat: Option<StatModel>,
    pub nominal: Option<NomModel>,
}

/// A teaching budget started in the application (statistical method).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogyCreateRequest {
    /// Name of the budget (e.g. « Budget pédagogique 2027 »).
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogySwitchRequest {
    pub program: String,
    /// First month of the generated calendar (`AAAA-MM`).
    pub start: String,
}

/// Size of a part of a model, for the journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Part {
    part: &'static str,
    items: usize,
}

fn j<T: Serialize>(x: &T) -> Option<serde_json::Value> {
    serde_json::to_value(x).ok()
}

type Compared = (
    &'static str,
    Option<serde_json::Value>,
    Option<serde_json::Value>,
    usize,
);

fn changed(parts: Vec<Compared>) -> Vec<Part> {
    parts
        .into_iter()
        .filter(|(_, x, y, _)| x != y)
        .map(|(part, _, _, items)| Part { part, items })
        .collect()
}

fn stat_changes(a: &StatModel, b: &StatModel) -> Vec<Part> {
    changed(vec![
        ("params", j(&a.params), j(&b.params), 1),
        ("scenario", j(&a.scenario), j(&b.scenario), 1),
        ("variants", j(&a.variants), j(&b.variants), b.variants.len()),
        ("programs", j(&a.programs), j(&b.programs), b.programs.len()),
        ("rates", j(&a.rates), j(&b.rates), b.rates.len()),
        ("curricula", j(&a.lines), j(&b.lines), b.lines.len()),
        ("headcounts", j(&a.cohorts), j(&b.cohorts), b.cohorts.len()),
    ])
}

fn nominal_changes(a: &NomModel, b: &NomModel) -> Vec<Part> {
    changed(vec![
        ("params", j(&a.params), j(&b.params), 1),
        ("headcounts", j(&a.cohorts), j(&b.cohorts), b.cohorts.len()),
        ("natures", j(&a.natures), j(&b.natures), b.natures.len()),
        ("calendar", j(&a.calendar), j(&b.calendar), b.calendar.len()),
        ("teachers", j(&a.teachers), j(&b.teachers), b.teachers.len()),
        (
            "assignments",
            j(&a.assignments),
            j(&b.assignments),
            b.assignments.len(),
        ),
    ])
}

fn invalid(code: &str) -> crate::error::AppError {
    err("INVALID_INPUT", &format!("pedagogy.edit.errors.{code}"))
}

impl ProjectService {
    /// Raw model of a method (salaries included): reserved to the roles that
    /// see them.
    pub fn pedagogy_model(&mut self, kind: WorkbookKind, now_ms: i64) -> ServiceResult<PedagogyModelView> {
        let user = self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let record = self
            .load_pedagogy(kind)?
            .ok_or_else(|| err("NOT_FOUND", "pedagogy.bridge.noWorkbook"))?;
        Ok(PedagogyModelView {
            kind,
            can_edit: allowed(user.role, &user.scope, Permission::EditData, Target::Global),
            stat: record.stat,
            nominal: record.nominal,
        })
    }

    /// Starts a statistical budget without a workbook: its programs,
    /// curricula, cohorts and rates are then entered in the editors. An
    /// existing statistical budget is never replaced (remove it first).
    pub fn pedagogy_create(&mut self, req: PedagogyCreateRequest, now_ms: i64) -> ServiceResult<()> {
        let user = self.require(now_ms, Permission::EditData, Target::Global)?;
        self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let name = req.name.trim();
        if name.is_empty() || name.chars().count() > 120 || name.chars().any(char::is_control) {
            return Err(invalid("name"));
        }
        if self.load_pedagogy(WorkbookKind::Statistical)?.is_some() {
            return Err(invalid("exists"));
        }
        let now = iso8601(now_ms);
        let record = PedagogyRecord {
            kind: WorkbookKind::Statistical,
            file_name: name.to_owned(),
            imported_at: now.clone(),
            author: user.login.clone(),
            stat: Some(blank_stat()),
            nominal: None,
            concordance: None,
            bridge: None,
            edited: Some((now, user.login.clone())),
        };
        self.store_pedagogy(&record)?;
        self.audit(
            now_ms,
            "PEDAGOGY_CREATED",
            "pedagogy",
            key(WorkbookKind::Statistical),
            None::<&()>,
            Some(&name),
        )
    }

    /// Saves the hypotheses changed in the editors. The check against the
    /// Excel totals no longer applies and is dropped.
    pub fn pedagogy_update(&mut self, req: PedagogyUpdateRequest, now_ms: i64) -> ServiceResult<()> {
        let user = self.require(now_ms, Permission::EditData, Target::Global)?;
        self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let record = self
            .load_pedagogy(req.kind)?
            .ok_or_else(|| err("NOT_FOUND", "pedagogy.bridge.noWorkbook"))?;
        let changes = match (req.kind, &req.stat, &req.nominal, &record.stat, &record.nominal) {
            (WorkbookKind::Statistical, Some(new), None, Some(old), _) => {
                check_stat(new).map_err(invalid)?;
                stat_changes(old, new)
            }
            (WorkbookKind::Nominative, None, Some(new), _, Some(old)) => {
                check_nominal(new).map_err(invalid)?;
                nominal_changes(old, new)
            }
            _ => return Err(invalid("kind")),
        };
        if changes.is_empty() {
            return Ok(());
        }
        let updated = PedagogyRecord {
            stat: req
                .stat
                .or(record.stat.clone())
                .filter(|_| req.kind == WorkbookKind::Statistical),
            nominal: req
                .nominal
                .or(record.nominal.clone())
                .filter(|_| req.kind == WorkbookKind::Nominative),
            concordance: None,
            edited: Some((iso8601(now_ms), user.login.clone())),
            ..record
        };
        self.store_pedagogy(&updated)?;
        self.audit(
            now_ms,
            "PEDAGOGY_EDITED",
            "pedagogy",
            key(req.kind),
            None::<&()>,
            Some(&changes),
        )
    }

    /// Generates the nominative model of a statistical program; it replaces
    /// the nominative workbook, whose parameters, natures, calendar and
    /// teachers are kept.
    pub fn pedagogy_switch(
        &mut self,
        req: PedagogySwitchRequest,
        now_ms: i64,
    ) -> ServiceResult<SwitchReport> {
        let user = self.require(now_ms, Permission::EditData, Target::Global)?;
        self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let source = self
            .load_pedagogy(WorkbookKind::Statistical)?
            .ok_or_else(|| err("NOT_FOUND", "pedagogy.bridge.noWorkbook"))?;
        let stat = source.stat.as_ref().ok_or_else(|| invalid("kind"))?;
        if !stat.programs.iter().any(|p| p.code == req.program) {
            return Err(invalid("program"));
        }
        let previous = self.load_pedagogy(WorkbookKind::Nominative)?;
        let base = previous.as_ref().and_then(|r| r.nominal.as_ref());
        let (model, report) = nominal_from_stat(stat, &req.program, &req.start, base);
        if report.lines == 0 {
            return Err(invalid("emptyProgram"));
        }
        check_nominal(&model).map_err(invalid)?;
        let now = iso8601(now_ms);
        let record = PedagogyRecord {
            kind: WorkbookKind::Nominative,
            file_name: format!("{} · {}", source.file_name, req.program),
            imported_at: now.clone(),
            author: user.login.clone(),
            stat: None,
            nominal: Some(model),
            concordance: None,
            bridge: previous.and_then(|r| r.bridge),
            edited: Some((now, user.login.clone())),
        };
        self.store_pedagogy(&record)?;
        self.audit(
            now_ms,
            "PEDAGOGY_SWITCHED",
            "pedagogy",
            key(WorkbookKind::Nominative),
            None::<&()>,
            Some(&(&req.program, report.lines)),
        )?;
        Ok(report)
    }
}
