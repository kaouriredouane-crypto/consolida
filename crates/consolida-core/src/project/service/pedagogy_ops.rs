//! Pedagogical budget in the project file (PRD §10): the input sheets of a
//! reference workbook are read by the interface, parsed by
//! `pedagogy::workbook`, and the resulting model is kept in the catalog
//! (kind `PEDAGOGY`, one record per method) and journalled. Every figure is
//! recomputed on read by the engines.
//!
//! The workbooks hold salaries and individual rates: importing and seeing
//! the detail by teacher require `ViewSalaries` (law 09-08); the other
//! readers of the dashboards see the aggregates only.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::pedagogy::bridge::GatewaySettings;
use crate::pedagogy::compare::{
    compare_curricula, compare_scenarios, curricula, CurriculumComparison, ScenarioResult,
};
use crate::pedagogy::concordance::{check_nominative, check_statistical, Concordance};
use crate::pedagogy::nominal::{self, NomModel, PermanentRow, VacataireRow};
use crate::pedagogy::nominal_report::{cohort_costs, dashboard, CohortCostReport, Dashboard, NomFilter};
use crate::pedagogy::stat::{self, StatModel};
use crate::pedagogy::stat_report::{report, StatReport};
use crate::pedagogy::steering::{
    nominal_alerts, nominal_profitability, sort_alerts, stat_alerts, stat_profitability, PedAlert,
    Profitability,
};
use crate::pedagogy::workbook::{detect, read_nominative, read_statistical, Sheets, WorkbookKind};
use crate::project::time::iso8601;
use crate::security::permissions::{access, Access, Permission, Target};

const KIND: &str = "PEDAGOGY";
pub const MAX_SHEETS: usize = 30;
pub const MAX_ROWS: usize = 5_000;
pub const MAX_COLS: usize = 200;
pub const MAX_CELL_LEN: usize = 1_000;
const MAX_FILE_NAME: usize = 200;

/// Stored record (one per method).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PedagogyRecord {
    pub kind: WorkbookKind,
    pub file_name: String,
    pub imported_at: String,
    pub author: String,
    pub stat: Option<StatModel>,
    pub nominal: Option<NomModel>,
    /// Check against the totals cached by Excel, made at the import.
    #[serde(default)]
    pub concordance: Option<Concordance>,
    /// Gateway settings (calendar, mapping, fees); kept by a new import.
    #[serde(default)]
    pub bridge: Option<GatewaySettings>,
    /// Last change made in the application (EX-PE71): date and login.
    #[serde(default)]
    pub edited: Option<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogyImportRequest {
    pub file_name: String,
    /// Input sheets: cell texts row by row.
    pub sheets: Sheets,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogySource {
    pub file_name: String,
    pub imported_at: String,
    pub author: String,
    /// `None` for a record imported before v0.6.1 or generated (demo), or
    /// once the hypotheses were changed in the application.
    pub concordance: Option<Concordance>,
    /// Date of the last change made in the application, if any.
    pub edited_at: Option<String>,
    pub edited_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatOverview {
    pub source: PedagogySource,
    pub report: StatReport,
    /// Curricula of each program, for the comparator (EX-PE12).
    #[cfg_attr(feature = "ts", ts(type = "Record<string, Array<string>>"))]
    pub curricula: BTreeMap<String, Vec<String>>,
    /// Active scenario and its variants side by side (empty without variant).
    pub scenarios: Vec<ScenarioResult>,
    /// Margin and break-even by program and by cohort (v1.1).
    pub profitability: Profitability,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogyCompareRequest {
    pub program: String,
    pub a: String,
    pub b: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CohortOption {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub year: i64,
    pub label: String,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NomOverview {
    pub source: PedagogySource,
    pub cohorts: Vec<CohortOption>,
    /// Semesters present in the curriculum (1 = S1…).
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub semesters: Vec<i64>,
    pub dashboard: Dashboard,
    pub costs: CohortCostReport,
    /// Detail by teacher: empty without `ViewSalaries`.
    pub permanents: Vec<PermanentRow>,
    pub vacataires: Vec<VacataireRow>,
    /// Margin and break-even by cohort (v1.1).
    pub profitability: Profitability,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogyOverview {
    pub can_import: bool,
    pub can_see_salaries: bool,
    pub statistical: Option<StatOverview>,
    pub nominal: Option<NomOverview>,
    /// Alerts centre of both methods, critical first (v1.1).
    pub alerts: Vec<PedAlert>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogyImportResult {
    pub kind: WorkbookKind,
    /// Warnings of the engine (unknown teachers, uncovered groups…).
    pub warnings: usize,
    pub concordance: Concordance,
}

pub(super) fn key(kind: WorkbookKind) -> &'static str {
    match kind {
        WorkbookKind::Statistical => "STAT",
        WorkbookKind::Nominative => "NOM",
    }
}

/// Size limits of an import request (CLAUDE.md §7: no unbounded input).
fn check_limits(req: &PedagogyImportRequest) -> ServiceResult<()> {
    let too_big = req.file_name.chars().count() > MAX_FILE_NAME
        || req.sheets.len() > MAX_SHEETS
        || req.sheets.iter().any(|(name, grid)| {
            name.chars().count() > 64
                || grid.len() > MAX_ROWS
                || grid
                    .iter()
                    .any(|row| row.len() > MAX_COLS || row.iter().any(|c| c.len() > MAX_CELL_LEN))
        });
    if too_big {
        return Err(err("INVALID_INPUT", "pedagogy.errors.tooLarge"));
    }
    Ok(())
}

impl ProjectService {
    pub(super) fn load_pedagogy(&self, kind: WorkbookKind) -> ServiceResult<Option<PedagogyRecord>> {
        Ok(self
            .repo
            .catalog(KIND)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<PedagogyRecord>(j).ok())
            .find(|r| r.kind == kind))
    }

    pub(crate) fn store_pedagogy(&mut self, record: &PedagogyRecord) -> ServiceResult<()> {
        let json = serde_json::to_string(record).map_err(|e| err_internal(&e))?;
        let sort = match record.kind {
            WorkbookKind::Statistical => 1,
            WorkbookKind::Nominative => 2,
        };
        self.repo
            .put_catalog(KIND, key(record.kind), sort, &json)
            .map_err(store)
    }

    fn salaries_access(&mut self, now_ms: i64) -> ServiceResult<bool> {
        let user = self.guard(now_ms, false)?;
        Ok(access(user.role, Permission::ViewSalaries) == Access::All)
    }

    /// Reports of the imported workbooks (every reader of the dashboards).
    pub fn pedagogy_overview(&mut self, filter: NomFilter, now_ms: i64) -> ServiceResult<PedagogyOverview> {
        self.view_scope(now_ms)?;
        let salaries = self.salaries_access(now_ms)?;
        let user = self.guard(now_ms, false)?;
        let can_import = salaries && access(user.role, Permission::EditData) == Access::All;
        let source = |r: &PedagogyRecord| PedagogySource {
            file_name: r.file_name.clone(),
            imported_at: r.imported_at.clone(),
            author: r.author.clone(),
            concordance: r.concordance.clone(),
            edited_at: r.edited.as_ref().map(|e| e.0.clone()),
            edited_by: r.edited.as_ref().map(|e| e.1.clone()),
        };
        let mut alerts = Vec::new();
        let statistical = self.load_pedagogy(WorkbookKind::Statistical)?.and_then(|r| {
            let model = r.stat.as_ref()?;
            let run = stat::run(model);
            let fees = r.bridge.as_ref().map(|b| b.tuition.as_slice()).unwrap_or(&[]);
            let profitability = stat_profitability(model, &run, fees);
            alerts.extend(stat_alerts(model, &run, &profitability));
            Some(StatOverview {
                source: source(&r),
                report: report(model, &run),
                curricula: curricula(model),
                scenarios: compare_scenarios(model),
                profitability,
            })
        });
        let nominal = self.load_pedagogy(WorkbookKind::Nominative)?.and_then(|r| {
            let model = r.nominal.as_ref()?;
            let run = nominal::run(model);
            let profitability = nominal_profitability(model, &run);
            alerts.extend(nominal_alerts(model, &run, &profitability, salaries));
            let mut semesters: Vec<i64> = model.assignments.iter().map(|a| a.semester).collect();
            semesters.sort_unstable();
            semesters.dedup();
            Some(NomOverview {
                source: source(&r),
                cohorts: model
                    .cohorts
                    .iter()
                    .map(|c| CohortOption {
                        year: c.year,
                        label: c.label.clone(),
                        active: c.active,
                    })
                    .collect(),
                semesters,
                dashboard: dashboard(model, &run, filter),
                costs: cohort_costs(model, &run),
                permanents: if salaries {
                    run.permanents.clone()
                } else {
                    Vec::new()
                },
                vacataires: if salaries {
                    run.vacataires.clone()
                } else {
                    Vec::new()
                },
                profitability,
            })
        });
        sort_alerts(&mut alerts);
        Ok(PedagogyOverview {
            can_import,
            can_see_salaries: salaries,
            statistical,
            nominal,
            alerts,
        })
    }

    /// Compares two curricula of a program at identical headcounts
    /// (EX-PE12): aggregates only, for every reader of the dashboards.
    pub fn pedagogy_compare(
        &mut self,
        req: PedagogyCompareRequest,
        now_ms: i64,
    ) -> ServiceResult<CurriculumComparison> {
        self.view_scope(now_ms)?;
        let record = self
            .load_pedagogy(WorkbookKind::Statistical)?
            .ok_or_else(|| err("NOT_FOUND", "pedagogy.bridge.noWorkbook"))?;
        let model = record
            .stat
            .as_ref()
            .ok_or_else(|| err("NOT_FOUND", "pedagogy.bridge.noWorkbook"))?;
        let known = curricula(model);
        let ok = known
            .get(&req.program)
            .is_some_and(|list| list.contains(&req.a) && list.contains(&req.b));
        if !ok {
            return Err(err("INVALID_INPUT", "pedagogy.compare.unknown"));
        }
        Ok(compare_curricula(model, &req.program, &req.a, &req.b))
    }

    /// Imports a reference workbook (replaces the one of the same method).
    pub fn pedagogy_import(
        &mut self,
        req: PedagogyImportRequest,
        now_ms: i64,
    ) -> ServiceResult<PedagogyImportResult> {
        let user = self.require(now_ms, Permission::EditData, Target::Global)?;
        self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        check_limits(&req)?;
        let names: Vec<&String> = req.sheets.keys().collect();
        let kind = detect(&names).ok_or_else(|| err("INVALID_INPUT", "pedagogy.errors.unknownLayout"))?;
        let (stat, nominal, warnings, concordance) = match kind {
            WorkbookKind::Statistical => {
                let model = read_statistical(&req.sheets)?;
                let run = stat::run(&model);
                let check = check_statistical(&req.sheets, &report(&model, &run));
                (Some(model), None, run.warnings.len(), check)
            }
            WorkbookKind::Nominative => {
                let model = read_nominative(&req.sheets)?;
                let run = nominal::run(&model);
                let check = check_nominative(&req.sheets, &model, &run);
                (None, Some(model), run.warnings.len(), check)
            }
        };
        let file_name = req.file_name.trim().to_owned();
        let record = PedagogyRecord {
            kind,
            file_name: file_name.clone(),
            imported_at: iso8601(now_ms),
            author: user.login.clone(),
            stat,
            nominal,
            concordance: Some(concordance.clone()),
            bridge: None,
            edited: None,
        };
        let previous = self.load_pedagogy(kind)?;
        let before = previous.as_ref().map(|r| r.file_name.clone());
        let record = PedagogyRecord {
            bridge: previous.and_then(|r| r.bridge),
            ..record
        };
        self.store_pedagogy(&record)?;
        // The journal keeps the file name, never the salaries it holds.
        self.audit(
            now_ms,
            "PEDAGOGY_IMPORTED",
            "pedagogy",
            key(kind),
            before.as_ref(),
            Some(&file_name),
        )?;
        Ok(PedagogyImportResult {
            kind,
            warnings,
            concordance,
        })
    }

    /// Removes the workbook of a method.
    pub fn pedagogy_remove(&mut self, kind: WorkbookKind, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Global)?;
        self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let Some(before) = self.load_pedagogy(kind)? else {
            return Ok(());
        };
        self.repo.delete_catalog(KIND, key(kind)).map_err(store)?;
        self.audit(
            now_ms,
            "PEDAGOGY_REMOVED",
            "pedagogy",
            key(kind),
            Some(&before.file_name),
            None::<&()>,
        )
    }
}

/// Excel export of an imported workbook (EX-PE72): values only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogyExport {
    pub kind: WorkbookKind,
    /// Name of the imported workbook (the file is named after it).
    pub source: String,
    pub sheets: Vec<crate::pedagogy::export::ExportSheet>,
}

impl ProjectService {
    /// Sheets of the export. Individual salaries are in it: reserved to the
    /// roles that see them (law 09-08), and journaled.
    pub fn pedagogy_export(&mut self, kind: WorkbookKind, now_ms: i64) -> ServiceResult<PedagogyExport> {
        self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let record = self
            .load_pedagogy(kind)?
            .ok_or_else(|| err("NOT_FOUND", "pedagogy.bridge.noWorkbook"))?;
        let sheets = match (&record.stat, &record.nominal) {
            (Some(m), _) => crate::pedagogy::export::stat_book(m, &stat::run(m)),
            (_, Some(m)) => crate::pedagogy::export::nominal_book(m, &nominal::run(m)),
            _ => Vec::new(),
        };
        self.audit(
            now_ms,
            "PEDAGOGY_EXPORTED",
            "pedagogy",
            key(kind),
            None::<&()>,
            Some(&record.file_name),
        )?;
        Ok(PedagogyExport {
            kind,
            source: record.file_name,
            sheets,
        })
    }
}
