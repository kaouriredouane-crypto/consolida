//! Gateway to the full budget (PRD EX-PE80, EX-PE81): the teaching budget,
//! valued and spread over the months, becomes amounts by account and month
//! that the service publishes as an import batch of the target version.
//!
//! Everything is a parameter of the user (owner's decisions of 04/12/2026):
//! - the **calendar** (one weight per month for S1, S2 and the annual
//!   amounts) spreads what the engines give by semester or by year;
//! - the **mapping** of each category to an account of the full budget;
//! - for the nominative method, the **basis** of the permanents (cash
//!   salaries or valued teaching hours), chosen at each publication;
//! - the tuition revenue is published too (statistical method: the fee per
//!   student of each program, a parameter; nominative: the workbook's).
//!
//! No cent is created or lost: every split uses the largest remainder rule
//! (invariant 4), and the plan keeps the total of each category.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::nominal::{NomModel, NomRun};
use super::nominal_report::{dashboard, NomFilter};
use super::stat::{BudgetSemester, StatRun};
use super::{money_dec, to_cents};
use crate::money::{allocate_largest_remainder, Money};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum GatewayCategory {
    /// Vacations, net of the withholding tax.
    Vacations,
    /// Withholding tax on the fees (retenue à la source).
    Withholding,
    /// Supervision of internships (statistical method).
    Internships,
    /// Exam supervision (statistical method).
    Surveillance,
    OtherCharges,
    /// Salaries (cash) or valued hours of the permanents.
    Permanents,
    /// Tuition fees.
    Revenue,
}

pub const CATEGORIES: [GatewayCategory; 7] = [
    GatewayCategory::Vacations,
    GatewayCategory::Withholding,
    GatewayCategory::Internships,
    GatewayCategory::Surveillance,
    GatewayCategory::OtherCharges,
    GatewayCategory::Permanents,
    GatewayCategory::Revenue,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum PermanentsBasis {
    /// Salaries paid (coût complet décaissé).
    Cash,
    /// Teaching hours × hourly cost (coût pédagogique valorisé).
    Valued,
}

/// One month of the gateway calendar: weights (any non-negative integers,
/// e.g. teaching weeks) of the amounts of S1, of S2 and of the year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GatewayMonth {
    /// `AAAA-MM`.
    pub month: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub s1: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub s2: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub annual: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GatewayMapping {
    pub category: GatewayCategory,
    /// Account of the full budget; `None` = not mapped yet.
    pub account: Option<String>,
}

/// Annual tuition fee per student of a program (statistical method).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TuitionFee {
    pub program: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GatewaySettings {
    pub calendar: Vec<GatewayMonth>,
    pub mapping: Vec<GatewayMapping>,
    pub tuition: Vec<TuitionFee>,
}

/// One amount to publish: category × month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GatewayLine {
    pub category: GatewayCategory,
    pub account: Option<String>,
    /// `AAAA-MM`.
    pub period: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GatewayTotal {
    pub category: GatewayCategory,
    pub account: Option<String>,
    /// Amount given by the engine.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
    /// Part that the calendar could not spread (all its weights are zero).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unspread: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GatewayPlan {
    /// Non-zero amounts by category and month, in calendar order.
    pub lines: Vec<GatewayLine>,
    pub totals: Vec<GatewayTotal>,
}

impl GatewayPlan {
    /// Categories with an amount but no account.
    pub fn unmapped(&self) -> Vec<GatewayCategory> {
        self.totals
            .iter()
            .filter(|t| t.cents != 0 && t.account.is_none())
            .map(|t| t.category)
            .collect()
    }

    pub fn unspread(&self) -> Vec<GatewayCategory> {
        self.totals
            .iter()
            .filter(|t| t.unspread != 0)
            .map(|t| t.category)
            .collect()
    }
}

/// Splits `total` over `weights` (largest remainder); `None` when every
/// weight is zero.
fn spread(total: i64, weights: &[i64]) -> Option<Vec<i64>> {
    if total == 0 {
        return Some(vec![0; weights.len()]);
    }
    if weights.iter().all(|w| *w <= 0) {
        return None;
    }
    let w: Vec<Decimal> = weights.iter().map(|x| Decimal::from((*x).max(0))).collect();
    allocate_largest_remainder(Money::from_cents(total), &w)
        .ok()
        .map(|parts| parts.into_iter().map(Money::cents).collect())
}

/// Accumulates amounts by category and month.
struct Plan<'a> {
    settings: &'a GatewaySettings,
    months: Vec<String>,
    amounts: BTreeMap<GatewayCategory, (Vec<i64>, i64, i64)>,
}

impl<'a> Plan<'a> {
    fn new(settings: &'a GatewaySettings, months: Vec<String>) -> Self {
        Self {
            settings,
            months,
            amounts: BTreeMap::new(),
        }
    }

    fn entry(&mut self, c: GatewayCategory) -> &mut (Vec<i64>, i64, i64) {
        let n = self.months.len();
        self.amounts.entry(c).or_insert_with(|| (vec![0; n], 0, 0))
    }

    /// Adds an amount already split by month (same order as `months`).
    fn add_months(&mut self, c: GatewayCategory, by_month: &[i64]) {
        let e = self.entry(c);
        for (slot, v) in e.0.iter_mut().zip(by_month) {
            *slot += v;
        }
        let total: i64 = by_month.iter().sum();
        e.1 += total;
    }

    /// Adds an amount spread by one column of the calendar.
    fn add_spread(&mut self, c: GatewayCategory, total: i64, weight: fn(&GatewayMonth) -> i64) {
        let weights: Vec<i64> = self
            .months
            .iter()
            .map(|m| {
                self.settings
                    .calendar
                    .iter()
                    .find(|b| &b.month == m)
                    .map_or(0, weight)
            })
            .collect();
        match spread(total, &weights) {
            Some(parts) => self.add_months(c, &parts),
            None => {
                let e = self.entry(c);
                e.1 += total;
                e.2 += total;
            }
        }
    }

    fn finish(self) -> GatewayPlan {
        let account = |c: GatewayCategory| {
            self.settings
                .mapping
                .iter()
                .find(|m| m.category == c)
                .and_then(|m| m.account.clone())
                .filter(|a| !a.trim().is_empty())
        };
        let mut plan = GatewayPlan::default();
        for c in CATEGORIES {
            let Some((_, total, unspread)) = self.amounts.get(&c) else {
                continue;
            };
            if *total == 0 {
                continue;
            }
            plan.totals.push(GatewayTotal {
                category: c,
                account: account(c),
                cents: *total,
                unspread: *unspread,
            });
        }
        for (i, month) in self.months.iter().enumerate() {
            for t in &plan.totals {
                let cents = self.amounts.get(&t.category).map_or(0, |a| a.0[i]);
                if cents != 0 {
                    plan.lines.push(GatewayLine {
                        category: t.category,
                        account: t.account.clone(),
                        period: month.clone(),
                        cents,
                    });
                }
            }
        }
        plan
    }
}

fn calendar_months(settings: &GatewaySettings) -> Vec<String> {
    settings.calendar.iter().map(|m| m.month.clone()).collect()
}

/// Statistical method: semester amounts spread by the S1 and S2 weights,
/// tuition by the annual weights.
pub fn stat_plan(run: &StatRun, settings: &GatewaySettings) -> GatewayPlan {
    let mut plan = Plan::new(settings, calendar_months(settings));
    for (semester, weight) in [
        (
            BudgetSemester::S1,
            (|m: &GatewayMonth| m.s1) as fn(&GatewayMonth) -> i64,
        ),
        (BudgetSemester::S2, |m: &GatewayMonth| m.s2),
    ] {
        let lines = run.lines.iter().filter(|l| l.semester == semester);
        let sum = |f: fn(&super::stat::StatLine) -> i64| lines.clone().map(f).sum::<i64>();
        for (c, total) in [
            (GatewayCategory::Vacations, sum(|l| l.vacations)),
            (GatewayCategory::Withholding, sum(|l| l.ras)),
            (GatewayCategory::Internships, sum(|l| l.internships)),
            (GatewayCategory::Surveillance, sum(|l| l.surveillance)),
            (GatewayCategory::OtherCharges, sum(|l| l.other_charges)),
            (GatewayCategory::Permanents, sum(|l| l.permanents)),
        ] {
            plan.add_spread(c, total, weight);
        }
    }
    // Students are counted on S1 (R-S36), × the fee of their program.
    let revenue: i64 = run
        .lines
        .iter()
        .filter(|l| l.semester == BudgetSemester::S1)
        .map(|l| {
            let fee = settings
                .tuition
                .iter()
                .find(|f| f.program == l.program)
                .map_or(0, |f| f.cents);
            l.headcount * fee
        })
        .sum();
    plan.add_spread(GatewayCategory::Revenue, revenue, |m| m.annual);
    plan.finish()
}

/// Nominative method: the engine already spreads the hours by month with
/// the workbook's calendar (R-N01); vacations and valued permanents follow
/// it. Cash salaries and tuition follow the annual weights.
pub fn nom_plan(
    model: &NomModel,
    run: &NomRun,
    settings: &GatewaySettings,
    basis: PermanentsBasis,
) -> GatewayPlan {
    let months: Vec<String> = model.calendar.iter().map(|m| m.month.clone()).collect();
    let n = months.len();
    let mut plan = Plan::new(settings, months);
    let rest = Decimal::ONE - Decimal::new(model.params.ras_rate_ppm, 6);
    let mut vac = vec![0_i64; n];
    let mut perm = vec![0_i64; n];
    let mut unspread_vac = 0;
    let mut unspread_perm = 0;
    for l in &run.lines {
        let hours: Vec<i64> = (0..n).map(|i| l.months.get(i).copied().unwrap_or(0)).collect();
        match spread(l.vac_cost, &hours) {
            Some(p) => p.iter().enumerate().for_each(|(i, v)| vac[i] += v),
            None => unspread_vac += l.vac_cost,
        }
        match spread(l.perm_cost, &hours) {
            Some(p) => p.iter().enumerate().for_each(|(i, v)| perm[i] += v),
            None => unspread_perm += l.perm_cost,
        }
    }
    // Vacations are valued gross (BRUT method): net + withholding = cost.
    let net: Vec<i64> = vac.iter().map(|v| to_cents(money_dec(*v) * rest)).collect();
    let withholding: Vec<i64> = vac.iter().zip(&net).map(|(v, n)| v - n).collect();
    plan.add_months(GatewayCategory::Vacations, &net);
    plan.add_months(GatewayCategory::Withholding, &withholding);
    if unspread_vac != 0 {
        let e = plan.entry(GatewayCategory::Vacations);
        e.1 += unspread_vac;
        e.2 += unspread_vac;
    }
    let d = dashboard(
        model,
        run,
        NomFilter {
            year: None,
            semester: None,
        },
    );
    match basis {
        PermanentsBasis::Valued => {
            plan.add_months(GatewayCategory::Permanents, &perm);
            if unspread_perm != 0 {
                let e = plan.entry(GatewayCategory::Permanents);
                e.1 += unspread_perm;
                e.2 += unspread_perm;
            }
        }
        PermanentsBasis::Cash => {
            plan.add_spread(GatewayCategory::Permanents, d.cash.permanents, |m| m.annual)
        }
    }
    plan.add_spread(GatewayCategory::Revenue, d.cash.revenue, |m| m.annual);
    plan.finish()
}

/// Calendar proposed before any setting: twelve months from `start`
/// (`AAAA-MM`), S1 on the first four, S2 on the next five, the year on the
/// nine teaching months. Every weight can then be changed.
pub fn default_calendar(start: &str) -> Vec<GatewayMonth> {
    let (y, m) = parse_month(start).unwrap_or((2026, 10));
    (0..12)
        .map(|i| {
            let k = (m - 1 + i) % 12 + 1;
            let year = y + (m - 1 + i) / 12;
            GatewayMonth {
                month: format!("{year:04}-{k:02}"),
                s1: i64::from(i < 4),
                s2: i64::from((4..9).contains(&i)),
                annual: i64::from(i < 9),
            }
        })
        .collect()
}

/// Calendar of a nominative workbook: its months, the year on each.
pub fn nominal_calendar(model: &NomModel) -> Vec<GatewayMonth> {
    model
        .calendar
        .iter()
        .map(|m| GatewayMonth {
            month: m.month.clone(),
            s1: 0,
            s2: 0,
            annual: 1,
        })
        .collect()
}

pub fn parse_month(s: &str) -> Option<(i32, i32)> {
    let (y, m) = s.split_once('-')?;
    let y: i32 = y.parse().ok()?;
    let m: i32 = m.parse().ok()?;
    ((2000..=2100).contains(&y) && (1..=12).contains(&m)).then_some((y, m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::pedagogy_models::{nominative, statistical};
    use crate::pedagogy::{nominal, stat};

    fn mapped() -> Vec<GatewayMapping> {
        CATEGORIES
            .iter()
            .map(|c| GatewayMapping {
                category: *c,
                account: Some(format!("{c:?}")),
            })
            .collect()
    }

    #[test]
    fn spreading_creates_no_cent() {
        assert_eq!(spread(100, &[1, 1, 1]), Some(vec![34, 33, 33]));
        assert_eq!(spread(-7, &[1, 0, 1]), Some(vec![-4, 0, -3]));
        assert_eq!(spread(5, &[0, 0]), None);
        assert_eq!(spread(0, &[0, 0]), Some(vec![0, 0]));
    }

    #[test]
    fn default_calendar_covers_twelve_months() {
        let c = default_calendar("2026-10");
        assert_eq!(c.len(), 12);
        assert_eq!(c[0].month, "2026-10");
        assert_eq!(c[3].month, "2027-01");
        assert_eq!(c[11].month, "2027-09");
        assert_eq!(c.iter().map(|m| m.s1).sum::<i64>(), 4);
        assert_eq!(c.iter().map(|m| m.s2).sum::<i64>(), 5);
        assert_eq!(c.iter().map(|m| m.annual).sum::<i64>(), 9);
    }

    #[test]
    fn statistical_plan_keeps_every_semester_total() {
        let model = statistical();
        let run = stat::run(&model);
        let settings = GatewaySettings {
            calendar: default_calendar("2026-10"),
            mapping: mapped(),
            tuition: vec![TuitionFee {
                program: "Médecine".into(),
                cents: 5_000_000,
            }],
        };
        let plan = stat_plan(&run, &settings);
        let total: i64 = run.lines.iter().map(|l| l.variable_cost + l.permanents).sum();
        let costs: i64 = plan
            .lines
            .iter()
            .filter(|l| l.category != GatewayCategory::Revenue)
            .map(|l| l.cents)
            .sum();
        assert_eq!(costs, total, "Σ mois = coût variable + permanents");
        let students: i64 = run
            .lines
            .iter()
            .filter(|l| l.semester == BudgetSemester::S1 && l.program == "Médecine")
            .map(|l| l.headcount)
            .sum();
        let revenue = plan
            .totals
            .iter()
            .find(|t| t.category == GatewayCategory::Revenue);
        assert_eq!(revenue.map(|t| t.cents), Some(students * 5_000_000));
        // S1 lands on October to January only.
        assert!(plan.lines.iter().all(|l| l.period.as_str() < "2027-07"));
        assert!(plan.unmapped().is_empty() && plan.unspread().is_empty());
    }

    #[test]
    fn an_empty_column_or_a_missing_account_is_reported() {
        let model = statistical();
        let run = stat::run(&model);
        let mut calendar = default_calendar("2026-10");
        calendar.iter_mut().for_each(|m| m.s2 = 0);
        let plan = stat_plan(
            &run,
            &GatewaySettings {
                calendar,
                mapping: Vec::new(),
                tuition: Vec::new(),
            },
        );
        assert!(plan.unspread().contains(&GatewayCategory::Vacations));
        assert!(plan.unmapped().contains(&GatewayCategory::Vacations));
    }

    #[test]
    fn nominal_plan_follows_the_basis_of_the_permanents() {
        let model = nominative();
        let run = nominal::run(&model);
        let settings = GatewaySettings {
            calendar: nominal_calendar(&model),
            mapping: mapped(),
            tuition: Vec::new(),
        };
        let d = dashboard(
            &model,
            &run,
            NomFilter {
                year: None,
                semester: None,
            },
        );
        let sum = |p: &GatewayPlan, c: GatewayCategory| -> i64 {
            p.lines.iter().filter(|l| l.category == c).map(|l| l.cents).sum()
        };
        let cash = nom_plan(&model, &run, &settings, PermanentsBasis::Cash);
        let vac = sum(&cash, GatewayCategory::Vacations) + sum(&cash, GatewayCategory::Withholding);
        assert_eq!(vac, d.cash.vac_cost, "vacations + retenue = coût vacataires");
        assert_eq!(sum(&cash, GatewayCategory::Permanents), d.cash.permanents);
        assert_eq!(sum(&cash, GatewayCategory::Revenue), d.cash.revenue);
        let valued = nom_plan(&model, &run, &settings, PermanentsBasis::Valued);
        assert_eq!(sum(&valued, GatewayCategory::Permanents), d.valued.permanents);
        assert!(cash.unspread().is_empty() && valued.unspread().is_empty());
    }
}
