//! Nominative method (PRD §10.5, Architecture reference workbook): one line
//! per element × teacher × range of groups, valued at the teacher's rate or
//! hourly cost, spread over the months by the teaching calendar.
//! Rules R-N01 to R-N25 of `RULES.md`.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::money::{allocate_largest_remainder, Money};

use super::{hours_dec, money_dec, to_cents, to_hours, PedWarning, RasMethod};

fn ppm(x: i64) -> Decimal {
    Decimal::new(x, 6)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum GroupMode {
    /// One group for the whole cohort.
    Whole,
    BySize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Nature {
    pub code: String,
    pub mode: GroupMode,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub size: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NomCohort {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub year: i64,
    pub label: String,
    pub active: bool,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Parity {
    Odd,
    Even,
    None,
}

/// One month of the teaching calendar (`PARAMETRES!C39:N45`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CalendarMonth {
    /// `AAAA-MM`.
    pub month: String,
    /// Effective teaching weeks, in ten-thousandths.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub weeks: i64,
    pub parity: Parity,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub internship_weight_ppm: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TeacherStatus {
    Permanent,
    Vacataire,
    /// Not charged (e.g. the pedagogical director, valued at 0).
    NonImpute,
}

/// One teacher of the referential (`PARAMETRES!B51:M80`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Teacher {
    pub code: String,
    pub status: TeacherStatus,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub monthly_cents: i64,
    /// Net hourly rate; `None` or 0 → default rate.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub hourly_cents: Option<i64>,
    /// Days per week, in ten-thousandths.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub days_per_week: i64,
    pub grade: String,
    /// Start of service `AAAA-MM-JJ`; `None` = first day of the calendar.
    pub start: Option<String>,
    pub contract: String,
}

/// One assignment line (`MAQUETTE!A7:L206`). Hours in ten-thousandths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Assignment {
    pub id: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub year: i64,
    /// Semester number of the cursus (1 = S1…).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub semester: i64,
    pub module_code: String,
    pub module_label: String,
    pub element: String,
    pub nature: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hours: i64,
    pub status: TeacherStatus,
    pub teacher: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub group_from: i64,
    /// 99 = up to the last group.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub group_to: i64,
    pub source_row: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NomParams {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub months_paid: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub charges_ppm: i64,
    /// Ten-thousandths of an hour.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hours_per_day: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub weeks_per_month: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub full_time_days: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub service_months: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub default_rate_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub overtime_rate_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub under_service_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub overtime_threshold_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub target_perm_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub semesters_per_year: i64,
    pub director_as_permanent: bool,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub odd_salary_share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ras_rate_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub tuition_cents: i64,
    /// Net hourly rates of the « semi-permanents become vacataires » scenarios.
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub scenario_rates_cents: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NomModel {
    pub params: NomParams,
    pub cohorts: Vec<NomCohort>,
    pub natures: Vec<Nature>,
    pub calendar: Vec<CalendarMonth>,
    pub teachers: Vec<Teacher>,
    pub assignments: Vec<Assignment>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum MonthKey {
    Odd,
    Even,
    Internship,
}

/// One line of `VOLUME` and `VALEUR`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NomLine {
    pub id: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub year: i64,
    pub cohort: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub semester: i64,
    pub module: String,
    pub element: String,
    pub nature: String,
    pub status: TeacherStatus,
    pub teacher: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub groups: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub groups_assured: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub curriculum_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub perm_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub director_hours: i64,
    pub key: MonthKey,
    /// Hours by month (sum = `hours`).
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub months: Vec<i64>,
    /// Valuation rate, retenue included, in cents per hour (display).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub rate_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub perm_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
    /// Cost by month (sum = `total`).
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub month_costs: Vec<i64>,
    pub unknown_teacher: bool,
    pub inconsistent_status: bool,
    /// On the first line of an element: groups assured − groups (R-N13).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub coverage_gap: i64,
    pub source_row: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ServiceStatus {
    NotEntered,
    UnderService,
    Overtime,
    Compliant,
}

/// One permanent of `PERMANENTS` (block A).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PermanentRow {
    pub code: String,
    pub contract: String,
    pub start: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub monthly_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub days_per_week: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub annual_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub contract_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hourly_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub monthly_contract: Vec<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub monthly_teaching: Vec<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub off_teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_share_ppm: i64,
    pub status: ServiceStatus,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub off_teaching_value: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub overtime_value: i64,
}

/// One vacataire of `VACATAIRES`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct VacataireRow {
    pub code: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub net_rate_cents: i64,
    /// Hours by cohort year.
    #[cfg_attr(feature = "ts", ts(type = "Record<string, number>"))]
    pub hours_by_year: BTreeMap<i64, i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub amount: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hours_share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ras: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NomRun {
    pub lines: Vec<NomLine>,
    pub permanents: Vec<PermanentRow>,
    pub vacataires: Vec<VacataireRow>,
    pub warnings: Vec<PedWarning>,
}

/// `1 ÷ (1 − rate)` of the withholding tax (`RAS_Facteur`, H11).
pub fn ras_coefficient(params: &NomParams) -> Decimal {
    Decimal::ONE + RasMethod::Brut.factor(ppm(params.ras_rate_ppm))
}

/// Groups of a cohort for a nature (R-N03).
pub fn groups(model: &NomModel, year: i64, nature: &str) -> i64 {
    let Some(c) = model.cohorts.iter().find(|c| c.year == year) else {
        return 0;
    };
    if !c.active {
        return 0;
    }
    match model.natures.iter().find(|n| n.code == nature) {
        Some(n) if n.mode == GroupMode::Whole => 1,
        Some(n) if n.size > 0 => (c.headcount + n.size - 1) / n.size,
        _ => 0,
    }
}

/// Monthly keys of the calendar (R-N01).
pub fn month_keys(model: &NomModel, key: MonthKey) -> Vec<Decimal> {
    let cal = &model.calendar;
    match key {
        MonthKey::Internship => cal.iter().map(|m| ppm(m.internship_weight_ppm)).collect(),
        MonthKey::Odd | MonthKey::Even => {
            let parity = if key == MonthKey::Odd {
                Parity::Odd
            } else {
                Parity::Even
            };
            let total: i64 = cal.iter().filter(|m| m.parity == parity).map(|m| m.weeks).sum();
            cal.iter()
                .map(|m| {
                    if m.parity == parity && total > 0 {
                        Decimal::from(m.weeks) / Decimal::from(total)
                    } else {
                        Decimal::ZERO
                    }
                })
                .collect()
        }
    }
}

/// Splits an integer total by decimal weights, to the unit (largest remainder).
fn split(total: i64, weights: &[Decimal]) -> Vec<i64> {
    if total == 0 || weights.iter().all(Decimal::is_zero) {
        return vec![0; weights.len()];
    }
    allocate_largest_remainder(Money::from_cents(total), weights)
        .map(|v| v.into_iter().map(Money::cents).collect())
        .unwrap_or_else(|_| vec![0; weights.len()])
}

/// Days since 1970-01-01 of a civil date (proleptic Gregorian).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn parse_ymd(s: &str) -> Option<(i64, i64, i64)> {
    let mut it = s.get(..10)?.split('-');
    let y = it.next()?.parse().ok()?;
    let m = it.next()?.parse().ok()?;
    let d = it.next()?.parse().ok()?;
    Some((y, m, d))
}

/// First and last day (as day numbers) of a calendar month `AAAA-MM`.
fn month_bounds(month: &str) -> Option<(i64, i64)> {
    let (y, m, _) = parse_ymd(&format!("{month}-01"))?;
    let first = days_from_civil(y, m, 1);
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    Some((first, days_from_civil(ny, nm, 1) - 1))
}

/// Contractual hours by month of a permanent (R-N21).
fn contract_months(model: &NomModel, t: &Teacher) -> Vec<Decimal> {
    let p = &model.params;
    let base = hours_dec(t.days_per_week) * hours_dec(p.hours_per_day) * Decimal::from(p.weeks_per_month);
    let start = t
        .start
        .as_deref()
        .and_then(parse_ymd)
        .map(|(y, m, d)| days_from_civil(y, m, d));
    model
        .calendar
        .iter()
        .enumerate()
        .map(|(i, m)| {
            if i64::try_from(i).unwrap_or(i64::MAX) >= p.service_months {
                return Decimal::ZERO;
            }
            let Some((first, last)) = month_bounds(&m.month) else {
                return Decimal::ZERO;
            };
            let from = start.map_or(first, |s| s.max(first));
            let ratio = Decimal::from(last - from + 1) / Decimal::from(last - first + 1);
            base * ratio.clamp(Decimal::ZERO, Decimal::ONE)
        })
        .collect()
}

struct PermCost {
    annual: Decimal,
    contract: Decimal,
    hourly: Decimal,
    months: Vec<Decimal>,
}

fn perm_cost(model: &NomModel, t: &Teacher) -> PermCost {
    let p = &model.params;
    let annual = money_dec(t.monthly_cents)
        * Decimal::from(p.months_paid)
        * (Decimal::ONE + ppm(p.charges_ppm))
        * ras_coefficient(p);
    let months = contract_months(model, t);
    let contract: Decimal = months.iter().copied().sum();
    let hourly = if contract.is_zero() {
        Decimal::ZERO
    } else {
        annual / contract
    };
    PermCost {
        annual,
        contract,
        hourly,
        months,
    }
}

/// Runs the nominative engine (`VOLUME`, `VALEUR`, `PERMANENTS`, `VACATAIRES`).
pub fn run(model: &NomModel) -> NomRun {
    let p = &model.params;
    let ras = ras_coefficient(p);
    let mut warnings = Vec::new();
    let perms: Vec<&Teacher> = model
        .teachers
        .iter()
        .filter(|t| t.status == TeacherStatus::Permanent)
        .collect();
    let perm_costs: BTreeMap<&str, PermCost> = perms
        .iter()
        .map(|t| (t.code.as_str(), perm_cost(model, t)))
        .collect();
    let keys: BTreeMap<MonthKey, Vec<Decimal>> = [MonthKey::Odd, MonthKey::Even, MonthKey::Internship]
        .into_iter()
        .map(|k| (k, month_keys(model, k)))
        .collect();
    let width = model.calendar.len();

    // Groups assured by element (R-N13).
    let mut assured: BTreeMap<(String, String), (i64, i64, usize)> = BTreeMap::new();
    let mut lines: Vec<NomLine> = Vec::new();
    for (i, a) in model.assignments.iter().enumerate() {
        let g = groups(model, a.year, &a.nature);
        let k = (a.group_to.min(g) - a.group_from + 1).max(0);
        let hours = a.hours.saturating_mul(k);
        let director = a.status == TeacherStatus::NonImpute;
        let perm = a.status == TeacherStatus::Permanent || (director && p.director_as_permanent);
        let key = if a.nature.eq_ignore_ascii_case("stage") {
            MonthKey::Internship
        } else if a.semester % 2 == 1 {
            MonthKey::Odd
        } else {
            MonthKey::Even
        };
        let teacher = model.teachers.iter().find(|t| t.code == a.teacher);
        let rate = match a.status {
            TeacherStatus::Vacataire => {
                let own = teacher.and_then(|t| t.hourly_cents).filter(|r| *r > 0);
                money_dec(own.unwrap_or(p.default_rate_cents)) * ras
            }
            TeacherStatus::Permanent => perm_costs
                .get(a.teacher.as_str())
                .map_or(Decimal::ZERO, |c| c.hourly),
            TeacherStatus::NonImpute => Decimal::ZERO,
        };
        let cost = to_cents(hours_dec(hours) * rate);
        let month_w = keys.get(&key).cloned().unwrap_or_default();
        let months = split(hours, &month_w);
        let month_costs = split(
            cost,
            &months.iter().map(|h| Decimal::from(*h)).collect::<Vec<_>>(),
        );
        let unknown = teacher.is_none();
        let inconsistent = a.status == TeacherStatus::Permanent
            && teacher.is_none_or(|t| t.status != TeacherStatus::Permanent);
        if unknown {
            warnings.push(PedWarning::new(
                "unknownTeacher",
                a.teacher.clone(),
                Some(a.id.clone()),
            ));
        }
        if inconsistent {
            warnings.push(PedWarning::new(
                "inconsistentStatus",
                a.teacher.clone(),
                Some(a.id.clone()),
            ));
        }
        let e = assured
            .entry((a.module_code.clone(), a.element.clone()))
            .or_insert((0, g, i));
        e.0 += k;
        lines.push(NomLine {
            id: a.id.clone(),
            year: a.year,
            cohort: model
                .cohorts
                .iter()
                .find(|c| c.year == a.year)
                .map_or_else(|| "?".to_owned(), |c| c.label.clone()),
            semester: a.semester,
            module: format!("{} - {}", a.module_code, a.module_label),
            element: a.element.clone(),
            nature: a.nature.clone(),
            status: a.status,
            teacher: a.teacher.clone(),
            groups: g,
            groups_assured: k,
            curriculum_hours: a.hours,
            hours,
            perm_hours: if perm { hours } else { 0 },
            vac_hours: if a.status == TeacherStatus::Vacataire {
                hours
            } else {
                0
            },
            director_hours: if director && !p.director_as_permanent {
                hours
            } else {
                0
            },
            key,
            months: if width == 0 { vec![] } else { months },
            rate_cents: to_cents(rate),
            vac_cost: if a.status == TeacherStatus::Vacataire {
                cost
            } else {
                0
            },
            perm_cost: if a.status == TeacherStatus::Permanent {
                cost
            } else {
                0
            },
            total: cost,
            month_costs,
            unknown_teacher: unknown,
            inconsistent_status: inconsistent,
            coverage_gap: 0,
            source_row: a.source_row,
        });
    }
    for ((_, element), (sum, g, first)) in &assured {
        if let Some(l) = lines.get_mut(*first) {
            l.coverage_gap = sum - g;
            if sum != g {
                warnings.push(PedWarning::new(
                    "coverageGap",
                    element.clone(),
                    Some(l.id.clone()),
                ));
            }
        }
    }

    let permanents = perms
        .iter()
        .filter_map(|t| {
            let c = perm_costs.get(t.code.as_str())?;
            let monthly_contract: Vec<i64> = c.months.iter().map(|h| to_hours(*h)).collect();
            let monthly_teaching: Vec<i64> = (0..width)
                .map(|m| {
                    lines
                        .iter()
                        .filter(|l| l.teacher == t.code && l.status == TeacherStatus::Permanent)
                        .map(|l| l.months.get(m).copied().unwrap_or(0))
                        .sum()
                })
                .collect();
            let contract_hours: i64 = monthly_contract.iter().sum();
            let teaching_hours: i64 = monthly_teaching.iter().sum();
            let off = contract_hours - teaching_hours;
            Some(PermanentRow {
                code: t.code.clone(),
                contract: t.contract.clone(),
                start: t.start.clone().unwrap_or_else(|| {
                    model
                        .calendar
                        .first()
                        .map(|m| format!("{}-01", m.month))
                        .unwrap_or_default()
                }),
                monthly_cents: t.monthly_cents,
                days_per_week: t.days_per_week,
                annual_cost: to_cents(c.annual),
                contract_hours,
                hourly_cost: to_cents(c.hourly),
                monthly_contract,
                teaching_hours,
                monthly_teaching,
                off_teaching_hours: off,
                teaching_share_ppm: super::ratio_ppm(teaching_hours, contract_hours),
                status: ServiceStatus::NotEntered,
                off_teaching_value: to_cents(hours_dec(off.max(0)) * c.hourly),
                overtime_value: to_cents(
                    hours_dec((teaching_hours - contract_hours).max(0))
                        * money_dec(p.overtime_rate_cents)
                        * ras,
                ),
            })
        })
        .collect();

    let total_vac_cost: i64 = lines.iter().map(|l| l.vac_cost).sum();
    let total_vac_hours: i64 = lines.iter().map(|l| l.vac_hours).sum();
    let vacataires = model
        .teachers
        .iter()
        .filter(|t| t.status == TeacherStatus::Vacataire)
        .map(|t| {
            let mine = || {
                lines
                    .iter()
                    .filter(|l| l.teacher == t.code && l.status == TeacherStatus::Vacataire)
            };
            let mut hours_by_year: BTreeMap<i64, i64> = BTreeMap::new();
            for l in mine() {
                *hours_by_year.entry(l.year).or_default() += l.hours;
            }
            let hours: i64 = mine().map(|l| l.hours).sum();
            let amount: i64 = lines
                .iter()
                .filter(|l| l.teacher == t.code)
                .map(|l| l.vac_cost)
                .sum();
            VacataireRow {
                code: t.code.clone(),
                net_rate_cents: t.hourly_cents.filter(|r| *r > 0).unwrap_or(p.default_rate_cents),
                hours_by_year,
                hours,
                amount,
                cost_share_ppm: super::ratio_ppm(amount, total_vac_cost),
                hours_share_ppm: super::ratio_ppm(hours, total_vac_hours),
                ras: to_cents(money_dec(amount) * ppm(p.ras_rate_ppm)),
            }
        })
        .collect();

    NomRun {
        lines,
        permanents,
        vacataires,
        warnings,
    }
}

/// Exact annual cost of the permanents (Σ salaries × months × (1 + charges) × RAS).
pub fn salaries_dec(model: &NomModel) -> Decimal {
    model
        .teachers
        .iter()
        .filter(|t| t.status == TeacherStatus::Permanent)
        .map(|t| perm_cost(model, t).annual)
        .sum()
}

/// Exact budgeted overtime value of the permanents (`PERMANENTS!V22`).
pub fn overtime_dec(model: &NomModel, run: &NomRun) -> Decimal {
    let p = &model.params;
    run.permanents
        .iter()
        .map(|r| {
            hours_dec((r.teaching_hours - r.contract_hours).max(0))
                * money_dec(p.overtime_rate_cents)
                * ras_coefficient(p)
        })
        .sum()
}

/// Exact contractual hours of a permanent (used by the reports).
pub fn contract_dec(model: &NomModel, t: &Teacher) -> Decimal {
    perm_cost(model, t).contract
}
