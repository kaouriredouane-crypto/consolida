//! Reports of the nominative engine: `DASHBOARD` (R-N26 to R-N28) and
//! `COÛT PÉDAGOGIQUE` (R-N29 to R-N31).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::nominal::{overtime_dec, ras_coefficient, salaries_dec, NomLine, NomModel, NomRun, TeacherStatus};
use super::{hours_dec, money_dec, per, ratio_ppm, to_cents, PedWarning, HOUR};

fn ppm(x: i64) -> Decimal {
    Decimal::new(x, 6)
}

/// Dashboard filters (`DASHBOARD!C6:C7`): `None` = « Tous ».
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NomFilter {
    /// Cohort year (1 = first year…).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub year: Option<i64>,
    /// Semester of the cursus (1 = S1…).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub semester: Option<i64>,
}

/// One column of the dashboard (cash cost or valued cost).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DashColumn {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub perm_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub director_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_cost: i64,
    /// Salary share (cash column) or 0.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub salary_share_ppm: i64,
    /// Salaries × share (cash) or valued permanent cost (valued).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub permanents: i64,
    /// Average hourly cost of the permanents (valued column).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub perm_hourly: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub students: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hours_per_student: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_per_student: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_per_hour: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub perm_hours_share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub perm_value_share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub target_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gap_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub revenue: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub margin: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub margin_rate_ppm: i64,
    /// Withholding included in the cost (cost × rate).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ras_included: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NatureCost {
    pub nature: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hourly: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ServiceSummary {
    /// Full-time equivalents, in ten-thousandths.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub fte: i64,
    /// Students per FTE, in ten-thousandths.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub supervision: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub contract_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub off_teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub off_teaching_value: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Dashboard {
    pub filter: NomFilter,
    pub cash: DashColumn,
    pub valued: DashColumn,
    pub natures: Vec<NatureCost>,
    pub service: ServiceSummary,
    pub warnings: Vec<PedWarning>,
}

fn keep(l: &NomLine, f: NomFilter) -> bool {
    f.year.is_none_or(|y| l.year == y) && f.semester.is_none_or(|s| l.semester == s)
}

/// Year of the cursus a semester belongs to (S1, S2 → 1; S3, S4 → 2…).
fn year_of(semester: i64) -> i64 {
    (semester + 1) / 2
}

/// Salary share `G17` (R-N26).
fn salary_share(model: &NomModel, f: NomFilter) -> Decimal {
    let active = model.cohorts.iter().filter(|c| c.active).count();
    let n = Decimal::from(i64::try_from(active).unwrap_or(0));
    match (f.year, f.semester) {
        (None, None) => Decimal::ONE,
        _ if n.is_zero() => Decimal::ZERO,
        (Some(_), None) => Decimal::ONE / n,
        (y, Some(s)) => {
            if y.is_some_and(|y| year_of(s) != y) {
                return Decimal::ZERO;
            }
            let odd = ppm(model.params.odd_salary_share_ppm);
            let part = if s % 2 == 1 { odd } else { Decimal::ONE - odd };
            part / n
        }
    }
}

fn students(model: &NomModel, f: NomFilter) -> i64 {
    let year = f.year.or(f.semester.map(year_of));
    model
        .cohorts
        .iter()
        .filter(|c| c.active && year.is_none_or(|y| c.year == y))
        .map(|c| c.headcount)
        .sum()
}

struct Base {
    hours: i64,
    perm_hours: i64,
    vac_hours: i64,
    director_hours: i64,
    vac_cost: i64,
    students: i64,
    revenue: i64,
}

fn column(model: &NomModel, b: &Base, permanents: i64, share_ppm: i64, perm_hourly: i64) -> DashColumn {
    let p = &model.params;
    let cost = b.vac_cost + permanents;
    let perm_hours_share_ppm = ratio_ppm(b.perm_hours, b.hours);
    let margin = b.revenue - cost;
    DashColumn {
        hours: b.hours,
        perm_hours: b.perm_hours,
        vac_hours: b.vac_hours,
        director_hours: b.director_hours,
        vac_cost: b.vac_cost,
        salary_share_ppm: share_ppm,
        permanents,
        perm_hourly,
        cost,
        students: b.students,
        hours_per_student: per(b.hours, b.students, 0, 0),
        cost_per_student: per(cost, b.students, 0, 0),
        cost_per_hour: per(cost * HOUR, b.hours, 0, 0),
        perm_hours_share_ppm,
        perm_value_share_ppm: ratio_ppm(permanents, cost),
        target_ppm: p.target_perm_ppm,
        gap_ppm: perm_hours_share_ppm - p.target_perm_ppm,
        revenue: b.revenue,
        margin,
        margin_rate_ppm: ratio_ppm(margin, b.revenue),
        ras_included: to_cents(money_dec(cost) * ppm(p.ras_rate_ppm)),
    }
}

/// Builds the dashboard for a filter (R-N26 to R-N28).
pub fn dashboard(model: &NomModel, run: &NomRun, filter: NomFilter) -> Dashboard {
    let p = &model.params;
    let lines: Vec<&NomLine> = run.lines.iter().filter(|l| keep(l, filter)).collect();
    let students = students(model, filter);
    let mut revenue = students * p.tuition_cents;
    if filter.semester.is_some() && p.semesters_per_year > 0 {
        revenue = to_cents(money_dec(revenue) / Decimal::from(p.semesters_per_year));
    }
    let base = Base {
        hours: lines.iter().map(|l| l.hours).sum(),
        perm_hours: lines.iter().map(|l| l.perm_hours).sum(),
        vac_hours: lines.iter().map(|l| l.vac_hours).sum(),
        director_hours: lines
            .iter()
            .filter(|l| l.status == TeacherStatus::NonImpute)
            .map(|l| l.hours)
            .sum(),
        vac_cost: lines.iter().map(|l| l.vac_cost).sum(),
        students,
        revenue,
    };
    let share = salary_share(model, filter);
    let salaries = to_cents((salaries_dec(model) + overtime_dec(model, run)) * share);
    let cash = column(model, &base, salaries, super::to_ppm(share), 0);
    let valued_perm: i64 = lines.iter().map(|l| l.perm_cost).sum();
    let status_perm_hours: i64 = lines
        .iter()
        .filter(|l| l.status == TeacherStatus::Permanent)
        .map(|l| l.hours)
        .sum();
    let hourly = per(valued_perm * HOUR, status_perm_hours, 0, 0);
    let valued = column(model, &base, valued_perm, 0, hourly);

    let mut natures: Vec<NatureCost> = model
        .natures
        .iter()
        .map(|n| {
            let mine = lines.iter().filter(|l| l.nature == n.code);
            let cost: i64 = mine.clone().map(|l| l.total).sum();
            let hours: i64 = mine.map(|l| l.hours).sum();
            NatureCost {
                nature: n.code.clone(),
                cost,
                hours,
                share_ppm: 0,
                hourly: per(cost * HOUR, hours, 0, 0),
            }
        })
        .collect();
    let total_cost: i64 = natures.iter().map(|n| n.cost).sum();
    for n in &mut natures {
        n.share_ppm = ratio_ppm(n.cost, total_cost);
    }

    let days: i64 = model
        .teachers
        .iter()
        .filter(|t| t.status == TeacherStatus::Permanent)
        .map(|t| t.days_per_week)
        .sum();
    let fte = per(days, p.full_time_days, 0, 0);
    let contract_hours: i64 = run.permanents.iter().map(|r| r.contract_hours).sum();
    let teaching_hours: i64 = run.permanents.iter().map(|r| r.teaching_hours).sum();
    let all_students = students_all(model);
    let service = ServiceSummary {
        fte,
        supervision: if fte == 0 {
            0
        } else {
            super::to_hours(Decimal::from(all_students) / hours_dec(fte))
        },
        contract_hours,
        teaching_hours,
        off_teaching_hours: contract_hours - teaching_hours,
        teaching_share_ppm: ratio_ppm(teaching_hours, contract_hours),
        off_teaching_value: run.permanents.iter().map(|r| r.off_teaching_value).sum(),
    };
    Dashboard {
        filter,
        cash,
        valued,
        natures,
        service,
        warnings: run.warnings.clone(),
    }
}

fn students_all(model: &NomModel) -> i64 {
    model
        .cohorts
        .iter()
        .filter(|c| c.active)
        .map(|c| c.headcount)
        .sum()
}

/// One cohort of a column of `COÛT PÉDAGOGIQUE`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CohortCost {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub year: i64,
    pub label: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub students: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub perm_hours: i64,
    /// Net cost of the semi-permanents allocated to the cohort.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub semi_net: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_net: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub net: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ras: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub full_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub revenue: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub margin: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub margin_rate_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_per_student: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum CostColumnKind {
    /// Current situation, semi-permanents shared equally.
    Equal,
    /// Current situation, shared by the permanent hours of the curriculum.
    Prorata,
    /// Semi-permanents become vacataires at a net hourly rate.
    Scenario,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CostColumn {
    pub kind: CostColumnKind,
    /// Net hourly rate of a scenario.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub rate_cents: Option<i64>,
    pub cohorts: Vec<CohortCost>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub full_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub margin: i64,
    /// Full cost − full cost of the current situation (prorata).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gap: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CohortCostReport {
    /// Net cost of the semi-permanents (`C18` total).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub semi_net: i64,
    pub columns: Vec<CostColumn>,
}

/// `COÛT PÉDAGOGIQUE` (R-N29 to R-N31).
pub fn cohort_costs(model: &NomModel, run: &NomRun) -> CohortCostReport {
    let p = &model.params;
    let rest = Decimal::ONE - ppm(p.ras_rate_ppm);
    let semi = money_dec(to_cents(
        salaries_dec(model) / ras_coefficient(p) + overtime_dec(model, run) * rest,
    ));
    let semi_net = to_cents(semi);
    let active: Vec<_> = model.cohorts.iter().filter(|c| c.active).collect();
    let perm_hours: Vec<i64> = active
        .iter()
        .map(|c| {
            run.lines
                .iter()
                .filter(|l| l.year == c.year && l.status == TeacherStatus::Permanent)
                .map(|l| l.hours)
                .sum()
        })
        .collect();
    let equal = crate::money::allocate_largest_remainder(
        crate::money::Money::from_cents(semi_net),
        &vec![Decimal::ONE; active.len()],
    )
    .map(|v| v.into_iter().map(crate::money::Money::cents).collect::<Vec<_>>())
    .unwrap_or_else(|_| vec![0; active.len()]);
    let prorata = if perm_hours.iter().all(|h| *h == 0) {
        vec![0; active.len()]
    } else {
        crate::money::allocate_largest_remainder(
            crate::money::Money::from_cents(semi_net),
            &perm_hours.iter().map(|h| Decimal::from(*h)).collect::<Vec<_>>(),
        )
        .map(|v| v.into_iter().map(crate::money::Money::cents).collect::<Vec<_>>())
        .unwrap_or_else(|_| vec![0; active.len()])
    };
    let build = |kind: CostColumnKind, rate: Option<i64>, semis: &[i64]| -> CostColumn {
        let cohorts: Vec<CohortCost> = active
            .iter()
            .zip(semis)
            .zip(&perm_hours)
            .map(|((c, semi), ph)| {
                let vac: i64 = run
                    .lines
                    .iter()
                    .filter(|l| l.year == c.year)
                    .map(|l| l.vac_cost)
                    .sum();
                let vac_net = to_cents(money_dec(vac) * rest);
                let net = semi + vac_net;
                let full = to_cents(money_dec(net) * ras_coefficient(p));
                let revenue = c.headcount * p.tuition_cents;
                CohortCost {
                    year: c.year,
                    label: c.label.clone(),
                    students: c.headcount,
                    perm_hours: *ph,
                    semi_net: *semi,
                    vac_net,
                    net,
                    ras: full - net,
                    full_cost: full,
                    revenue,
                    margin: revenue - full,
                    margin_rate_ppm: ratio_ppm(revenue - full, revenue),
                    cost_per_student: per(full, c.headcount, 0, 0),
                }
            })
            .collect();
        let full_cost = cohorts.iter().map(|c| c.full_cost).sum();
        let margin = cohorts.iter().map(|c| c.margin).sum();
        CostColumn {
            kind,
            rate_cents: rate,
            cohorts,
            full_cost,
            margin,
            gap: 0,
        }
    };
    let mut columns = vec![
        build(CostColumnKind::Equal, None, &equal),
        build(CostColumnKind::Prorata, None, &prorata),
    ];
    for rate in &p.scenario_rates_cents {
        let semis: Vec<i64> = perm_hours
            .iter()
            .map(|h| to_cents(hours_dec(*h) * money_dec(*rate)))
            .collect();
        columns.push(build(CostColumnKind::Scenario, Some(*rate), &semis));
    }
    let reference = columns.get(1).map_or(0, |c| c.full_cost);
    for c in &mut columns {
        c.gap = c.full_cost - reference;
    }
    CohortCostReport { semi_net, columns }
}
