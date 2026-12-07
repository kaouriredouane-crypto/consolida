//! Steering of the teaching budget (v1.1): profitability by program and by
//! cohort, with the break-even headcount, and the alerts centre that gathers
//! every threshold the engines already check (EX-PE32, EX-PE42, EX-PE44) and
//! their warnings.
//!
//! Profitability rules:
//! - revenue = tuition fee per student × headcount (statistical method: the
//!   fee of each program, set in the gateway settings; nominative method:
//!   the fee of the workbook, `tuition_cents`);
//! - cost = full cost of the engine (statistical: `full_cost`, permanents
//!   included when the workbook includes them; nominative: column
//!   « Prorata » of `COÛT PÉDAGOGIQUE`, the reference situation);
//! - a margin is returned only when the scope has revenue **and** costs
//!   (invariant 6): the coverage is always returned with it;
//! - break-even headcount = ⌈cost ÷ fee⌉, at an unchanged group structure
//!   (the cost of a cohort depends on its groups, not directly on each
//!   student); safety margin = headcount − break-even.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::bridge::TuitionFee;
use super::nominal::{NomModel, NomRun, ServiceStatus};
use super::nominal_report::{cohort_costs, dashboard, CostColumnKind, NomFilter};
use super::stat::{BudgetSemester, StatLine, StatModel, StatRun};
use super::workbook::WorkbookKind;
use super::{ratio_ppm, PedWarning};

/// Whether a margin can be computed (invariant 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ProfitCoverage {
    /// Revenue and costs: the margin is computed.
    Full,
    /// No tuition fee for this scope: no revenue, no margin.
    NoRevenue,
    /// No cost (no teaching): no margin.
    NoCost,
}

/// Profitability of a program, a cohort or the whole pole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProfitRow {
    /// Program code (`None`: the whole pole).
    pub program: Option<String>,
    /// Cohort label (`None`: a program or the whole pole).
    pub cohort: Option<String>,
    pub label: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount: i64,
    /// Annual fee per student, in cents (`None`: not set or mixed).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub fee: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub revenue: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost: i64,
    pub coverage: ProfitCoverage,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub margin: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub margin_rate_ppm: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_per_student: i64,
    /// Students needed to cover the cost, at an unchanged group structure.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub break_even: Option<i64>,
    /// Headcount − break-even (negative: below the break-even).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub safety: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Profitability {
    pub method: WorkbookKind,
    /// One row per program (statistical) or a single row (nominative).
    pub programs: Vec<ProfitRow>,
    pub cohorts: Vec<ProfitRow>,
    pub total: ProfitRow,
    /// Programs without a tuition fee (statistical method).
    pub missing_fees: Vec<String>,
}

/// ⌈a ÷ b⌉ for a non-negative `a` and a positive `b`.
fn ceil_div(a: i64, b: i64) -> i64 {
    if a <= 0 {
        0
    } else {
        (a - 1) / b + 1
    }
}

fn row(
    program: Option<String>,
    cohort: Option<String>,
    label: String,
    headcount: i64,
    fee: Option<i64>,
    revenue: i64,
    cost: i64,
) -> ProfitRow {
    let coverage = if revenue <= 0 {
        ProfitCoverage::NoRevenue
    } else if cost <= 0 {
        ProfitCoverage::NoCost
    } else {
        ProfitCoverage::Full
    };
    let full = coverage == ProfitCoverage::Full;
    let break_even = fee.filter(|f| *f > 0 && full).map(|f| ceil_div(cost, f));
    ProfitRow {
        program,
        cohort,
        label,
        headcount,
        fee,
        revenue,
        cost,
        coverage,
        margin: full.then_some(revenue - cost),
        margin_rate_ppm: full.then(|| ratio_ppm(revenue - cost, revenue)),
        cost_per_student: super::per(cost, headcount, 0, 0),
        break_even,
        safety: break_even.map(|b| headcount - b),
    }
}

/// The single fee shared by every part of a scope, if they all have one.
fn common_fee(fees: impl Iterator<Item = Option<i64>>) -> Option<i64> {
    let mut seen: Option<i64> = None;
    for f in fees {
        let f = f?;
        match seen {
            Some(s) if s != f => return None,
            _ => seen = Some(f),
        }
    }
    seen
}

/// Profitability of the statistical method.
pub fn stat_profitability(model: &StatModel, run: &StatRun, fees: &[TuitionFee]) -> Profitability {
    let fee_of: BTreeMap<&str, i64> = fees
        .iter()
        .filter(|f| f.cents > 0)
        .map(|f| (f.program.as_str(), f.cents))
        .collect();
    let headcount = |of: &[&StatLine]| -> i64 {
        of.iter()
            .filter(|l| l.semester == BudgetSemester::S1)
            .map(|l| l.headcount)
            .sum()
    };
    let cost = |of: &[&StatLine]| -> i64 { of.iter().map(|l| l.full_cost).sum() };

    let mut cohorts = Vec::new();
    for c in &model.cohorts {
        let of: Vec<&StatLine> = run.lines.iter().filter(|l| l.cohort == c.label).collect();
        if of.is_empty() {
            continue;
        }
        let hc = headcount(&of);
        let fee = fee_of.get(c.program.as_str()).copied();
        cohorts.push(row(
            Some(c.program.clone()),
            Some(c.label.clone()),
            c.label.clone(),
            hc,
            fee,
            fee.map_or(0, |f| f * hc),
            cost(&of),
        ));
    }
    let mut programs = Vec::new();
    let mut missing_fees = Vec::new();
    for p in &model.programs {
        let of: Vec<&ProfitRow> = cohorts
            .iter()
            .filter(|r| r.program.as_deref() == Some(p.code.as_str()))
            .collect();
        if of.is_empty() {
            continue;
        }
        let fee = fee_of.get(p.code.as_str()).copied();
        if fee.is_none() {
            missing_fees.push(p.code.clone());
        }
        programs.push(row(
            Some(p.code.clone()),
            None,
            p.label.clone(),
            of.iter().map(|r| r.headcount).sum(),
            fee,
            of.iter().map(|r| r.revenue).sum(),
            of.iter().map(|r| r.cost).sum(),
        ));
    }
    // The pole has a margin only if every program has its fee (invariant 6:
    // no margin on a scope whose revenue is partly missing).
    let all_fees = missing_fees.is_empty();
    let total = row(
        None,
        None,
        String::new(),
        programs.iter().map(|r| r.headcount).sum(),
        // A mixed fee has no single break-even: it is given by program only.
        common_fee(programs.iter().map(|r| r.fee)),
        programs.iter().map(|r| r.revenue).sum(),
        programs.iter().map(|r| r.cost).sum(),
    );
    let total = if all_fees {
        total
    } else {
        ProfitRow {
            coverage: ProfitCoverage::NoRevenue,
            margin: None,
            margin_rate_ppm: None,
            break_even: None,
            safety: None,
            ..total
        }
    };
    Profitability {
        method: WorkbookKind::Statistical,
        programs,
        cohorts,
        total,
        missing_fees,
    }
}

/// Profitability of the nominative method (column « Prorata »).
pub fn nominal_profitability(model: &NomModel, run: &NomRun) -> Profitability {
    let costs = cohort_costs(model, run);
    let fee = Some(model.params.tuition_cents).filter(|f| *f > 0);
    let column = costs.columns.iter().find(|c| c.kind == CostColumnKind::Prorata);
    let cohorts: Vec<ProfitRow> = column
        .map(|c| {
            c.cohorts
                .iter()
                .map(|k| {
                    row(
                        None,
                        Some(k.label.clone()),
                        k.label.clone(),
                        k.students,
                        fee,
                        fee.map_or(0, |f| f * k.students),
                        k.full_cost,
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let total = row(
        None,
        None,
        String::new(),
        cohorts.iter().map(|r| r.headcount).sum(),
        fee,
        cohorts.iter().map(|r| r.revenue).sum(),
        cohorts.iter().map(|r| r.cost).sum(),
    );
    Profitability {
        method: WorkbookKind::Nominative,
        programs: vec![total.clone()],
        cohorts,
        total,
        missing_fees: Vec::new(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum AlertSeverity {
    Critical,
    Warning,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum AlertCode {
    /// Margin below zero (program or cohort).
    NegativeMargin,
    /// Vacataire share of the scenario above the internal ceiling (EX-PE32).
    VacShareAboveCap,
    /// No authorised rate for a kind of teaching.
    NoRate,
    /// Share of the permanents in the hours below the target (EX-PE44).
    PermShareBelowTarget,
    /// Permanent under the service threshold (EX-PE42).
    UnderService,
    /// Permanent above 100 % of the service: overtime (EX-PE42).
    Overtime,
    /// Groups assigned differ from the groups to open.
    CoverageGap,
    /// Teacher missing from the register (default rate applied).
    UnknownTeacher,
    InconsistentStatus,
    UnknownProgram,
    /// Cohort whose margin is below zero (below its break-even headcount).
    NegativeCohortMargin,
    /// Program without a tuition fee: no margin.
    MissingTuition,
    EmptyCohort,
}

impl AlertCode {
    pub fn severity(self) -> AlertSeverity {
        use AlertCode::*;
        match self {
            NegativeMargin | VacShareAboveCap | NoRate => AlertSeverity::Critical,
            PermShareBelowTarget | UnderService | Overtime | CoverageGap | UnknownTeacher
            | UnknownProgram | NegativeCohortMargin => AlertSeverity::Warning,
            InconsistentStatus | MissingTuition | EmptyCohort => AlertSeverity::Info,
        }
    }

    fn of_warning(code: &str) -> Option<Self> {
        Some(match code {
            "noRate" => AlertCode::NoRate,
            "coverageGap" => AlertCode::CoverageGap,
            "unknownTeacher" => AlertCode::UnknownTeacher,
            "inconsistentStatus" => AlertCode::InconsistentStatus,
            "unknownProgram" => AlertCode::UnknownProgram,
            "emptyCohort" => AlertCode::EmptyCohort,
            // Reported with its value and threshold below.
            _ => return None,
        })
    }
}

/// One alert of the alerts centre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedAlert {
    pub code: AlertCode,
    pub severity: AlertSeverity,
    pub method: WorkbookKind,
    /// Program, cohort, teacher code, scenario… (empty when aggregated).
    pub subject: String,
    /// Source line (assignment or curriculum line), when there is one.
    pub line: Option<String>,
    /// Occurrences merged into this alert (1 unless aggregated).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub count: i64,
    /// Measured value (ratio in millionths, or students).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub value: Option<i64>,
    /// Threshold it is compared with (same unit as `value`).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub threshold: Option<i64>,
    /// Amount at stake, in cents (margin, overtime…).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub amount: Option<i64>,
}

impl PedAlert {
    fn new(code: AlertCode, method: WorkbookKind, subject: impl Into<String>) -> Self {
        Self {
            code,
            severity: code.severity(),
            method,
            subject: subject.into(),
            line: None,
            count: 1,
            value: None,
            threshold: None,
            amount: None,
        }
    }
}

fn warnings_alerts(method: WorkbookKind, warnings: &[PedWarning], out: &mut Vec<PedAlert>) {
    for w in warnings {
        if let Some(code) = AlertCode::of_warning(&w.code) {
            out.push(PedAlert {
                line: w.line.clone(),
                ..PedAlert::new(code, method, w.subject.clone())
            });
        }
    }
}

fn profit_alerts(p: &Profitability, out: &mut Vec<PedAlert>) {
    for program in &p.missing_fees {
        out.push(PedAlert::new(
            AlertCode::MissingTuition,
            p.method,
            program.clone(),
        ));
    }
    let scoped = if p.method == WorkbookKind::Statistical {
        p.programs.iter().chain(p.cohorts.iter()).collect::<Vec<_>>()
    } else {
        std::iter::once(&p.total).chain(p.cohorts.iter()).collect()
    };
    for r in scoped {
        let (code, subject) = match &r.cohort {
            Some(c) => (AlertCode::NegativeCohortMargin, c.clone()),
            None => (AlertCode::NegativeMargin, r.label.clone()),
        };
        if let Some(m) = r.margin.filter(|m| *m < 0) {
            out.push(PedAlert {
                amount: Some(m),
                value: Some(r.headcount),
                threshold: r.break_even,
                ..PedAlert::new(code, p.method, subject)
            });
        }
    }
}

/// Alerts of the statistical method.
pub fn stat_alerts(model: &StatModel, run: &StatRun, profit: &Profitability) -> Vec<PedAlert> {
    let mut out = Vec::new();
    let s = &model.scenario;
    let cap = model.params.vac_share_max_ppm;
    if s.vac_share_ppm > cap {
        out.push(PedAlert {
            value: Some(s.vac_share_ppm),
            threshold: Some(cap),
            ..PedAlert::new(
                AlertCode::VacShareAboveCap,
                WorkbookKind::Statistical,
                s.code.clone(),
            )
        });
    }
    profit_alerts(profit, &mut out);
    warnings_alerts(WorkbookKind::Statistical, &run.warnings, &mut out);
    out
}

/// Alerts of the nominative method. Without `ViewSalaries`, the alerts on
/// individual permanents are merged into one alert per kind, without teacher
/// code or amount (law 09-08).
pub fn nominal_alerts(
    model: &NomModel,
    run: &NomRun,
    profit: &Profitability,
    salaries: bool,
) -> Vec<PedAlert> {
    let method = WorkbookKind::Nominative;
    let p = &model.params;
    let mut out = Vec::new();
    profit_alerts(profit, &mut out);
    let dash = dashboard(
        model,
        run,
        NomFilter {
            year: None,
            semester: None,
        },
    );
    let share = dash.valued.perm_hours_share_ppm;
    if p.target_perm_ppm > 0 && dash.valued.hours > 0 && share < p.target_perm_ppm {
        out.push(PedAlert {
            value: Some(share),
            threshold: Some(p.target_perm_ppm),
            ..PedAlert::new(AlertCode::PermShareBelowTarget, method, String::new())
        });
    }
    for (status, code) in [
        (ServiceStatus::UnderService, AlertCode::UnderService),
        (ServiceStatus::Overtime, AlertCode::Overtime),
    ] {
        let rows: Vec<_> = run.permanents.iter().filter(|r| r.status == status).collect();
        if rows.is_empty() {
            continue;
        }
        let threshold = match code {
            AlertCode::UnderService => p.under_service_ppm,
            _ => p.overtime_threshold_ppm,
        };
        if salaries {
            for r in rows {
                out.push(PedAlert {
                    value: Some(r.teaching_share_ppm),
                    threshold: Some(threshold),
                    amount: (code == AlertCode::Overtime).then_some(r.overtime_value),
                    ..PedAlert::new(code, method, r.code.clone())
                });
            }
        } else {
            out.push(PedAlert {
                count: i64::try_from(rows.len()).unwrap_or(i64::MAX),
                threshold: Some(threshold),
                ..PedAlert::new(code, method, String::new())
            });
        }
    }
    warnings_alerts(method, &run.warnings, &mut out);
    out
}

/// Sorts the alerts: critical first, then by code, method and subject.
pub fn sort_alerts(alerts: &mut [PedAlert]) {
    alerts.sort_by(|a, b| {
        (a.severity, a.code, a.method as u8, &a.subject, &a.line).cmp(&(
            b.severity,
            b.code,
            b.method as u8,
            &b.subject,
            &b.line,
        ))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn break_even_rounds_up_and_needs_revenue_and_cost() {
        assert_eq!(ceil_div(0, 7), 0);
        assert_eq!(ceil_div(14, 7), 2);
        assert_eq!(ceil_div(15, 7), 3);
        let r = row(None, None, "A".into(), 10, Some(1_000), 10_000, 12_500);
        assert_eq!(r.coverage, ProfitCoverage::Full);
        assert_eq!(r.margin, Some(-2_500));
        assert_eq!(r.margin_rate_ppm, Some(-250_000));
        assert_eq!(r.break_even, Some(13));
        assert_eq!(r.safety, Some(-3));
        assert_eq!(r.cost_per_student, 1_250);
        let none = row(None, None, "B".into(), 10, None, 0, 12_500);
        assert_eq!(none.coverage, ProfitCoverage::NoRevenue);
        assert_eq!((none.margin, none.break_even), (None, None));
        let free = row(None, None, "C".into(), 10, Some(1_000), 10_000, 0);
        assert_eq!(free.coverage, ProfitCoverage::NoCost);
        assert_eq!(free.margin, None);
    }

    #[test]
    fn a_mixed_fee_has_no_common_value() {
        assert_eq!(common_fee([Some(5), Some(5)].into_iter()), Some(5));
        assert_eq!(common_fee([Some(5), Some(6)].into_iter()), None);
        assert_eq!(common_fee([Some(5), None].into_iter()), None);
    }

    #[test]
    fn critical_alerts_come_first() {
        let m = WorkbookKind::Statistical;
        let mut v = vec![
            PedAlert::new(AlertCode::EmptyCohort, m, "x"),
            PedAlert::new(AlertCode::UnderService, m, "y"),
            PedAlert::new(AlertCode::NegativeMargin, m, "z"),
        ];
        sort_alerts(&mut v);
        let sev: Vec<_> = v.iter().map(|a| a.severity).collect();
        assert_eq!(
            sev,
            vec![
                AlertSeverity::Critical,
                AlertSeverity::Warning,
                AlertSeverity::Info
            ]
        );
    }
}
