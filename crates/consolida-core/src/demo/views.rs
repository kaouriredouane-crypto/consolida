//! View models of the mock-up, computed from the demo cube. The interface
//! only formats them (CLAUDE.md C6).

use serde::{Deserialize, Serialize};

use super::data::{
    self, BuRole, BudgetType, Family, Sector, BUS, CLINIC_BEDS, ENTITIES, PATIENT_DAYS_ACTUAL,
    PATIENT_DAYS_BUDGET, STUDENTS, YTD_DAYS,
};
use super::facts::{
    account_index, bu_index, entity_index, family_of, ratio_bps, Cube, Fact, Line, Mode, Version, CURRENT_FY,
    LAST_ACTUAL_MONTH, PRIOR_FY,
};
use super::rng::SplitMix64;
use crate::money::Money;

const YTD: std::ops::RangeInclusive<u8> = 0..=LAST_ACTUAL_MONTH;
const REMAINING: std::ops::RangeInclusive<u8> = (LAST_ACTUAL_MONTH + 1)..=11;

/// Budget, actual and comparisons of one row (year-to-date).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Figures {
    pub budget: Money,
    pub actual: Money,
    pub variance: Money,
    /// Variance relative to |budget|, in basis points; `None` if no budget.
    pub variance_bps: Option<i32>,
    /// Favourable for the result (values are signed by impact on result).
    pub favorable: bool,
    pub prior: Money,
    /// Landing, method A: actual year-to-date + remaining budget.
    pub landing: Money,
}

impl Figures {
    fn from_signed(budget: i64, actual: i64, prior: i64, landing: i64) -> Self {
        let variance = actual - budget;
        Self {
            budget: Money::from_cents(budget),
            actual: Money::from_cents(actual),
            variance: Money::from_cents(variance),
            variance_bps: ratio_bps(variance, budget.abs()),
            favorable: variance >= 0,
            prior: Money::from_cents(prior),
            landing: Money::from_cents(landing),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum RowKind {
    Family,
    Account,
    Entity,
    Bu,
    Subtotal,
    System,
}

/// One line of the consolidated income statement (D02).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PnlRow {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: RowKind,
    pub level: u32,
    /// Family, account, subtotal or system code, entity or BU code.
    pub code: String,
    pub has_children: bool,
    pub figures: Figures,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CoverageItem {
    pub bu_code: String,
    pub amount: Money,
}

/// Coverage indicator returned with every margin (invariant 6, EX-C20).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Coverage {
    pub total_bus: u32,
    pub complete_bus: u32,
    pub margin_complete_scope: Money,
    pub charges_only: Vec<CoverageItem>,
    pub products_only: Vec<CoverageItem>,
    pub unallocated_costs: Money,
    pub unmatched_revenue: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DrillBu {
    pub entity_code: String,
    pub bu_code: String,
    pub budget: Money,
    pub actual: Money,
    pub variance: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DrillMonth {
    pub period: String,
    pub budget: Money,
    pub actual: Money,
}

/// Imported line at the origin of a figure (invariant 8, EX-D10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SourceLine {
    pub batch_id: u32,
    pub file_name: String,
    pub sheet: String,
    pub row: u32,
    pub user: String,
    pub imported_at: String,
    pub entity_code: String,
    pub bu_code: String,
    pub amount: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AccountDrill {
    pub account_code: String,
    pub by_bu: Vec<DrillBu>,
    pub monthly: Vec<DrillMonth>,
    pub sources: Vec<SourceLine>,
    /// Amount eliminated in consolidated mode (0 for external accounts).
    pub eliminated: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Pnl {
    pub aggregated: Vec<PnlRow>,
    pub consolidated: Vec<PnlRow>,
    pub coverage: Coverage,
    pub drills: Vec<AccountDrill>,
}

/// Typed parameter of a generated message (formatted by the interface).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum MessageParam {
    Money { name: String, cents: Money },
    Bps { name: String, value: i32 },
    Count { name: String, value: i32 },
    Entity { name: String, code: String },
    Bu { name: String, code: String },
}

/// Message whose text lives in i18n (`key`), filled with typed values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Message {
    pub key: String,
    pub params: Vec<MessageParam>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum KpiUnit {
    Money,
    MoneyPerStudent,
    Percent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Kpi {
    pub code: String,
    pub unit: KpiUnit,
    /// Whole MAD for money units (MAD per student for `MONEY_PER_STUDENT`),
    /// basis points for `PERCENT`. Costs are shown as positive magnitudes;
    /// `favorable` carries the reading.
    pub actual: i32,
    pub budget: i32,
    pub variance: i32,
    pub variance_bps: Option<i32>,
    pub favorable: bool,
    pub spark_actual: Vec<i32>,
    pub spark_budget: Vec<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum StepKind {
    Start,
    Delta,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct WaterfallStep {
    /// `BUDGET`, `ACTUAL`, `OTHERS`, `IC_DIFF`, a family or an entity code.
    pub code: String,
    pub kind: StepKind,
    pub amount: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct VarianceItem {
    pub account_code: String,
    pub entity_code: String,
    pub figures: Figures,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KeyMessage {
    pub message: Message,
    pub author: String,
    pub entity_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct HeatCell {
    pub entity_code: String,
    pub family: Family,
    pub figures: Figures,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Reciprocity {
    pub seller_code: String,
    pub buyer_code: String,
    pub revenue_declared: Money,
    pub charge_declared: Money,
    pub difference: Money,
    pub matched: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TrendPoint {
    pub period: String,
    pub actual: Money,
    pub budget: Money,
    pub prior: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Summary {
    pub headline: Message,
    pub kpis: Vec<Kpi>,
    pub key_messages: Vec<KeyMessage>,
    pub waterfall_by_family: Vec<WaterfallStep>,
    pub waterfall_by_entity: Vec<WaterfallStep>,
    pub top_unfavorable: Vec<VarianceItem>,
    pub top_favorable: Vec<VarianceItem>,
    pub heatmap: Vec<HeatCell>,
    pub reciprocity: Vec<Reciprocity>,
    pub revenue_trend: Vec<TrendPoint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BuView {
    pub code: String,
    pub name: String,
    pub budget_type: BudgetType,
    pub role: BuRole,
    pub activity: String,
    pub owner: String,
    pub budget_revenue: Money,
    pub budget_charges: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct EntityView {
    pub code: String,
    pub name: String,
    pub short_name: String,
    pub sector: Sector,
    pub currency: String,
    pub fy_start_month: u32,
    pub ownership_bps: i32,
    pub city: String,
    pub budget_revenue: Money,
    pub budget_charges: Money,
    pub bus: Vec<BuView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Structure {
    pub holding_name: String,
    pub currency: String,
    pub entities: Vec<EntityView>,
    pub activities: Vec<String>,
    pub campuses: Vec<String>,
}

/// Period label `AAAA-MM` of a fiscal-year month (FY starts in September).
pub fn period(fy: u8, month: u8) -> String {
    let start_year = 2025 + u32::from(fy);
    let calendar = 9 + u32::from(month);
    let (year, month) = if calendar > 12 {
        (start_year + 1, calendar - 12)
    } else {
        (start_year, calendar)
    };
    format!("{year}-{month:02}")
}

/// The 12 rolling months ending with the last closed month.
fn rolling_months() -> Vec<(u8, u8)> {
    let mut months: Vec<(u8, u8)> = ((LAST_ACTUAL_MONTH + 1)..=11).map(|m| (PRIOR_FY, m)).collect();
    months.extend((0..=LAST_ACTUAL_MONTH).map(|m| (CURRENT_FY, m)));
    months
}

pub struct Views<'a> {
    cube: &'a Cube,
}

impl<'a> Views<'a> {
    pub fn new(cube: &'a Cube) -> Self {
        Self { cube }
    }

    fn figures(&self, mode: Mode, filter: impl Fn(&Fact) -> bool + Copy) -> Figures {
        let budget = self.cube.sum(mode, Version::Budget, CURRENT_FY, YTD, filter);
        let actual = self.cube.sum(mode, Version::Actual, CURRENT_FY, YTD, filter);
        let prior = self.cube.sum(mode, Version::Actual, PRIOR_FY, YTD, filter);
        let remaining = self
            .cube
            .sum(mode, Version::Budget, CURRENT_FY, REMAINING, filter);
        Figures::from_signed(budget, actual, prior, actual + remaining)
    }

    // ----- Income statement -------------------------------------------------

    pub fn pnl(&self) -> Pnl {
        Pnl {
            aggregated: self.pnl_rows(Mode::Aggregated),
            consolidated: self.pnl_rows(Mode::Consolidated),
            coverage: self.coverage(),
            drills: self.drills(),
        }
    }

    fn pnl_rows(&self, mode: Mode) -> Vec<PnlRow> {
        let mut rows = Vec::new();
        let subtotal_after = |family: Family| match family {
            Family::External => Some(("VALUE_ADDED", Family::External)),
            Family::Personnel => Some(("EBITDA", Family::Personnel)),
            Family::Depreciation => Some(("OPERATING_RESULT", Family::Depreciation)),
            Family::Financial => Some(("CURRENT_RESULT", Family::Financial)),
            Family::IncomeTax => Some(("NET_RESULT", Family::IncomeTax)),
            _ => None,
        };

        for family in Family::ALL {
            self.push_family(&mut rows, mode, family);
            if family == Family::OtherIncome && mode == Mode::Consolidated {
                rows.push(PnlRow {
                    id: "SYS:IC_DIFF".to_owned(),
                    parent_id: None,
                    kind: RowKind::System,
                    level: 0,
                    code: "IC_DIFF".to_owned(),
                    has_children: false,
                    figures: self.figures(mode, |f| f.line == Line::IcDiff),
                });
            }
            if let Some((code, last)) = subtotal_after(family) {
                // Subtotals include every line up to `last` (and the gap).
                let figures = self.figures(mode, move |f| family_of(f.line).is_none_or(|fam| fam <= last));
                rows.push(PnlRow {
                    id: format!("S:{code}"),
                    parent_id: None,
                    kind: RowKind::Subtotal,
                    level: 0,
                    code: code.to_owned(),
                    has_children: false,
                    figures,
                });
            }
        }
        rows
    }

    fn push_family(&self, rows: &mut Vec<PnlRow>, mode: Mode, family: Family) {
        let family_id = format!("F:{family:?}").to_uppercase();
        let family_code = serde_json::to_value(family)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default();
        rows.push(PnlRow {
            id: family_id.clone(),
            parent_id: None,
            kind: RowKind::Family,
            level: 0,
            code: family_code,
            has_children: true,
            figures: self.figures(mode, move |f| family_of(f.line) == Some(family)),
        });
        for (account, def) in data::ACCOUNTS
            .iter()
            .enumerate()
            .filter(|(_, a)| a.family == family)
        {
            let line = Line::Account(account);
            let account_id = format!("A:{}", def.code);
            let account_figures = self.figures(mode, move |f| f.line == line);
            if account_figures.budget.is_zero()
                && account_figures.actual.is_zero()
                && account_figures.prior.is_zero()
            {
                continue;
            }
            rows.push(PnlRow {
                id: account_id.clone(),
                parent_id: Some(family_id.clone()),
                kind: RowKind::Account,
                level: 1,
                code: def.code.to_owned(),
                has_children: true,
                figures: account_figures,
            });
            for (entity, e) in ENTITIES.iter().enumerate() {
                let figures = self.figures(mode, move |f| f.line == line && f.entity == entity);
                if figures.budget.is_zero() && figures.actual.is_zero() && figures.prior.is_zero() {
                    continue;
                }
                let entity_id = format!("{account_id}:E:{}", e.code);
                rows.push(PnlRow {
                    id: entity_id.clone(),
                    parent_id: Some(account_id.clone()),
                    kind: RowKind::Entity,
                    level: 2,
                    code: e.code.to_owned(),
                    has_children: true,
                    figures,
                });
                for (bu, b) in BUS.iter().enumerate().filter(|(_, b)| b.entity == e.code) {
                    let figures = self.figures(mode, move |f| f.line == line && f.bu == bu);
                    if figures.budget.is_zero() && figures.actual.is_zero() && figures.prior.is_zero() {
                        continue;
                    }
                    rows.push(PnlRow {
                        id: format!("{entity_id}:B:{}", b.code),
                        parent_id: Some(entity_id.clone()),
                        kind: RowKind::Bu,
                        level: 3,
                        code: b.code.to_owned(),
                        has_children: false,
                        figures,
                    });
                }
            }
        }
    }

    /// EX-C20/C21: margin on the complete scope, unallocated costs and
    /// unmatched revenue (actuals, year-to-date, aggregated).
    pub fn coverage(&self) -> Coverage {
        let mut complete = 0;
        let mut margin = 0;
        let mut charges_only = Vec::new();
        let mut products_only = Vec::new();
        for (bu, b) in BUS.iter().enumerate() {
            let sum = |income: bool| {
                self.cube
                    .sum(Mode::Aggregated, Version::Actual, CURRENT_FY, YTD, move |f| {
                        f.bu == bu && family_of(f.line).is_some_and(|fam| fam.is_income() == income)
                    })
            };
            let (income, costs) = (sum(true), sum(false));
            match (income != 0, costs != 0) {
                (true, true) => {
                    complete += 1;
                    margin += income + costs;
                }
                (false, true) => charges_only.push(CoverageItem {
                    bu_code: b.code.to_owned(),
                    amount: Money::from_cents(costs),
                }),
                (true, false) => products_only.push(CoverageItem {
                    bu_code: b.code.to_owned(),
                    amount: Money::from_cents(income),
                }),
                (false, false) => {}
            }
        }
        let unallocated = charges_only.iter().map(|c| c.amount.cents()).sum();
        let unmatched = products_only.iter().map(|c| c.amount.cents()).sum();
        Coverage {
            total_bus: BUS.len() as u32,
            complete_bus: complete,
            margin_complete_scope: Money::from_cents(margin),
            charges_only,
            products_only,
            unallocated_costs: Money::from_cents(unallocated),
            unmatched_revenue: Money::from_cents(unmatched),
        }
    }

    fn drills(&self) -> Vec<AccountDrill> {
        let batches = [
            (12, "UA", "ctrl.ua"),
            (13, "UB", "ctrl.ub"),
            (14, "CC", "ctrl.clinique"),
            (15, "HO", "cg.groupe"),
        ];
        let mut drills = Vec::new();
        for (account, def) in data::ACCOUNTS.iter().enumerate() {
            let line = Line::Account(account);
            let mut by_bu = Vec::new();
            let mut sources = Vec::new();
            for (bu, b) in BUS.iter().enumerate() {
                let fig = self.figures(Mode::Aggregated, move |f| f.line == line && f.bu == bu);
                if fig.budget.is_zero() && fig.actual.is_zero() {
                    continue;
                }
                by_bu.push(DrillBu {
                    entity_code: b.entity.to_owned(),
                    bu_code: b.code.to_owned(),
                    budget: fig.budget,
                    actual: fig.actual,
                    variance: fig.variance,
                });
                if let Some((batch, entity, user)) = batches.iter().find(|(_, e, _)| *e == b.entity) {
                    sources.push(SourceLine {
                        batch_id: *batch,
                        file_name: format!("Realise_{entity}_2026-27_M07.xlsx"),
                        sheet: "Réalisé".to_owned(),
                        row: 12 + (account as u32) * 3 + (bu as u32 % 3),
                        user: (*user).to_owned(),
                        imported_at: "2027-04-08".to_owned(),
                        entity_code: b.entity.to_owned(),
                        bu_code: b.code.to_owned(),
                        amount: fig.actual,
                    });
                }
            }
            if by_bu.is_empty() {
                continue;
            }
            let monthly = YTD
                .map(|m| DrillMonth {
                    period: period(CURRENT_FY, m),
                    budget: Money::from_cents(self.cube.sum(
                        Mode::Aggregated,
                        Version::Budget,
                        CURRENT_FY,
                        m..=m,
                        |f| f.line == line,
                    )),
                    actual: Money::from_cents(self.cube.sum(
                        Mode::Aggregated,
                        Version::Actual,
                        CURRENT_FY,
                        m..=m,
                        |f| f.line == line,
                    )),
                })
                .collect();
            let eliminated = self
                .cube
                .facts
                .iter()
                .filter(|f| {
                    f.elimination
                        && f.line == line
                        && f.version == Version::Actual
                        && f.fy == CURRENT_FY
                        && YTD.contains(&f.month)
                })
                .map(|f| f.cents)
                .sum();
            drills.push(AccountDrill {
                account_code: def.code.to_owned(),
                by_bu,
                monthly,
                sources,
                eliminated: Money::from_cents(eliminated),
            });
        }
        drills
    }

    // ----- Executive summary ------------------------------------------------

    pub fn summary(&self) -> Summary {
        let mode = Mode::Consolidated;
        let net = self.figures(mode, |_| true);
        let entity_variances: Vec<(usize, i64)> = (0..ENTITIES.len())
            .map(|e| {
                (
                    e,
                    self.figures(mode, move |f| f.entity == e && f.line != Line::IcDiff)
                        .variance
                        .cents(),
                )
            })
            .collect();
        let driver = entity_variances
            .iter()
            .max_by_key(|(_, v)| *v)
            .map(|(e, _)| *e)
            .unwrap_or(0);
        let headline = Message {
            key: if net.favorable {
                "summary.headline.above"
            } else {
                "summary.headline.below"
            }
            .to_owned(),
            params: vec![
                MessageParam::Money {
                    name: "amount".into(),
                    cents: Money::from_cents(net.variance.cents().abs()),
                },
                MessageParam::Bps {
                    name: "pct".into(),
                    value: net.variance_bps.unwrap_or(0).abs(),
                },
                MessageParam::Entity {
                    name: "entity".into(),
                    code: ENTITIES[driver].code.to_owned(),
                },
            ],
        };

        Summary {
            headline,
            kpis: self.kpis(),
            key_messages: self.key_messages(),
            waterfall_by_family: self.waterfall_by_family(),
            waterfall_by_entity: self.waterfall_by_entity(),
            top_unfavorable: self.top_variances(false),
            top_favorable: self.top_variances(true),
            heatmap: self.heatmap(),
            reciprocity: self.reciprocity(),
            revenue_trend: self.revenue_trend(),
        }
    }

    fn monthly(&self, version: Version, filter: impl Fn(&Fact) -> bool + Copy) -> Vec<i64> {
        rolling_months()
            .into_iter()
            .map(|(fy, m)| self.cube.sum(Mode::Consolidated, version, fy, m..=m, filter))
            .collect()
    }

    fn money_kpi(&self, code: &str, filter: impl Fn(&Fact) -> bool + Copy, magnitude: bool) -> Kpi {
        let fig = self.figures(Mode::Consolidated, filter);
        let shown =
            |v: i64| -> i32 { i32::try_from(if magnitude { v.abs() } else { v } / 100).unwrap_or(i32::MAX) };
        let actual = shown(fig.actual.cents());
        let budget = shown(fig.budget.cents());
        Kpi {
            code: code.to_owned(),
            unit: KpiUnit::Money,
            actual,
            budget,
            variance: actual - budget,
            variance_bps: ratio_bps(i64::from(actual - budget), i64::from(budget.abs())),
            favorable: fig.favorable,
            spark_actual: self
                .monthly(Version::Actual, filter)
                .into_iter()
                .map(shown)
                .collect(),
            spark_budget: self
                .monthly(Version::Budget, filter)
                .into_iter()
                .map(shown)
                .collect(),
        }
    }

    fn kpis(&self) -> Vec<Kpi> {
        let revenue = |f: &Fact| family_of(f.line) == Some(Family::Revenue);
        let ebitda = |f: &Fact| family_of(f.line).is_none_or(|fam| fam <= Family::Personnel);
        let personnel = |f: &Fact| family_of(f.line) == Some(Family::Personnel);
        let mut kpis = vec![
            self.money_kpi("REVENUE", revenue, false),
            self.money_kpi("EBITDA", ebitda, false),
            self.money_kpi("PERSONNEL", personnel, true),
            self.money_kpi("NET_RESULT", |_| true, false),
        ];

        // Tuition revenue per student (education entities).
        let tuition = |f: &Fact| matches!(f.line, Line::Account(a) if data::ACCOUNTS[a].code == "7111" || data::ACCOUNTS[a].code == "7112");
        let students_budget: i64 = STUDENTS.iter().map(|s| s.1).sum();
        let students_actual: i64 = STUDENTS.iter().map(|s| s.2).sum();
        let fig = self.figures(Mode::Consolidated, tuition);
        let per =
            |cents: i64, students: i64| -> i32 { i32::try_from(cents / 100 / students.max(1)).unwrap_or(0) };
        let actual = per(fig.actual.cents(), students_actual);
        let budget = per(fig.budget.cents(), students_budget);
        kpis.push(Kpi {
            code: "REVENUE_PER_STUDENT".to_owned(),
            unit: KpiUnit::MoneyPerStudent,
            actual,
            budget,
            variance: actual - budget,
            variance_bps: ratio_bps(i64::from(actual - budget), i64::from(budget)),
            favorable: actual >= budget,
            spark_actual: self
                .monthly(Version::Actual, tuition)
                .into_iter()
                .map(|c| per(c, students_actual))
                .collect(),
            spark_budget: self
                .monthly(Version::Budget, tuition)
                .into_iter()
                .map(|c| per(c, students_budget))
                .collect(),
        });

        // Bed occupancy of the clinic, in basis points.
        let capacity = CLINIC_BEDS * YTD_DAYS;
        let actual = ratio_bps(PATIENT_DAYS_ACTUAL, capacity).unwrap_or(0);
        let budget = ratio_bps(PATIENT_DAYS_BUDGET, capacity).unwrap_or(0);
        let mut rng = SplitMix64::new(0x0CC0_7A7E);
        kpis.push(Kpi {
            code: "BED_OCCUPANCY".to_owned(),
            unit: KpiUnit::Percent,
            actual,
            budget,
            variance: actual - budget,
            variance_bps: None,
            favorable: actual >= budget,
            spark_actual: (0..12)
                .map(|i| (7_650 + i * 40 + rng.symmetric(120)) as i32)
                .collect(),
            spark_budget: vec![budget; 12],
        });
        kpis
    }

    fn key_messages(&self) -> Vec<KeyMessage> {
        let med = bu_index("MED");
        let hos = bu_index("HOS");
        let tuition = account_index("7111");
        let med_tuition = self.figures(Mode::Aggregated, move |f| {
            f.bu == med && f.line == Line::Account(tuition)
        });
        let nursing = self.figures(Mode::Aggregated, move |f| {
            f.bu == hos
                && matches!(f.line, Line::Account(a) if data::ACCOUNTS[a].code == "6172" || data::ACCOUNTS[a].code == "6176")
        });
        let gap = self
            .cube
            .sum(Mode::Consolidated, Version::Actual, CURRENT_FY, YTD, |f| {
                f.line == Line::IcDiff
            });
        let students = STUDENTS
            .iter()
            .find(|s| s.0 == "MED")
            .map(|s| s.2 - s.1)
            .unwrap_or(0);
        vec![
            KeyMessage {
                message: Message {
                    key: "messages.medicineStudents".into(),
                    params: vec![
                        MessageParam::Count {
                            name: "students".into(),
                            value: students as i32,
                        },
                        MessageParam::Money {
                            name: "amount".into(),
                            cents: med_tuition.variance,
                        },
                        MessageParam::Bu {
                            name: "bu".into(),
                            code: "MED".into(),
                        },
                    ],
                },
                author: "Contrôle de gestion groupe".into(),
                entity_code: "UA".into(),
            },
            KeyMessage {
                message: Message {
                    key: "messages.nursingPayroll".into(),
                    params: vec![
                        MessageParam::Money {
                            name: "amount".into(),
                            cents: Money::from_cents(nursing.variance.cents().abs()),
                        },
                        MessageParam::Bps {
                            name: "pct".into(),
                            value: nursing.variance_bps.unwrap_or(0).abs(),
                        },
                        MessageParam::Entity {
                            name: "entity".into(),
                            code: "CC".into(),
                        },
                    ],
                },
                author: "Direction financière Clinique".into(),
                entity_code: "CC".into(),
            },
            KeyMessage {
                message: Message {
                    key: "messages.intragroupGap".into(),
                    params: vec![
                        MessageParam::Money {
                            name: "amount".into(),
                            cents: Money::from_cents(gap.abs()),
                        },
                        MessageParam::Entity {
                            name: "seller".into(),
                            code: "HO".into(),
                        },
                        MessageParam::Entity {
                            name: "buyer".into(),
                            code: "CC".into(),
                        },
                    ],
                },
                author: "Contrôle de gestion groupe".into(),
                entity_code: "HO".into(),
            },
        ]
    }

    fn waterfall(&self, deltas: Vec<(String, i64)>, max_items: usize) -> Vec<WaterfallStep> {
        let budget = self
            .cube
            .sum(Mode::Consolidated, Version::Budget, CURRENT_FY, YTD, |_| true);
        let actual = self
            .cube
            .sum(Mode::Consolidated, Version::Actual, CURRENT_FY, YTD, |_| true);
        let mut deltas: Vec<(String, i64)> = deltas.into_iter().filter(|(_, v)| *v != 0).collect();
        deltas.sort_by_key(|(_, v)| std::cmp::Reverse(v.abs()));
        // Items below 5 % of the largest effect are grouped in « Autres ».
        let largest = deltas.first().map(|(_, v)| v.abs()).unwrap_or(0);
        let significant = deltas
            .iter()
            .take_while(|(_, v)| v.abs() * 20 >= largest)
            .count()
            .max(1);
        let limit = max_items.min(significant + 1);
        if deltas.len() > limit {
            let others: i64 = deltas[limit - 1..].iter().map(|(_, v)| v).sum();
            deltas.truncate(limit - 1);
            deltas.push(("OTHERS".to_owned(), others));
        }
        if deltas.len() > max_items {
            let others: i64 = deltas[max_items - 1..].iter().map(|(_, v)| v).sum();
            deltas.truncate(max_items - 1);
            deltas.push(("OTHERS".to_owned(), others));
        }
        let mut steps = vec![WaterfallStep {
            code: "BUDGET".into(),
            kind: StepKind::Start,
            amount: Money::from_cents(budget),
        }];
        steps.extend(deltas.into_iter().map(|(code, v)| WaterfallStep {
            code,
            kind: StepKind::Delta,
            amount: Money::from_cents(v),
        }));
        steps.push(WaterfallStep {
            code: "ACTUAL".into(),
            kind: StepKind::End,
            amount: Money::from_cents(actual),
        });
        steps
    }

    fn waterfall_by_family(&self) -> Vec<WaterfallStep> {
        let mut deltas: Vec<(String, i64)> = Family::ALL
            .iter()
            .map(|fam| {
                let fam = *fam;
                let code = serde_json::to_value(fam)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_default();
                (
                    code,
                    self.figures(Mode::Consolidated, move |f| family_of(f.line) == Some(fam))
                        .variance
                        .cents(),
                )
            })
            .collect();
        deltas.push((
            "IC_DIFF".into(),
            self.figures(Mode::Consolidated, |f| f.line == Line::IcDiff)
                .variance
                .cents(),
        ));
        self.waterfall(deltas, 8)
    }

    fn waterfall_by_entity(&self) -> Vec<WaterfallStep> {
        let mut deltas: Vec<(String, i64)> = ENTITIES
            .iter()
            .enumerate()
            .map(|(e, def)| {
                (
                    def.code.to_owned(),
                    self.figures(Mode::Consolidated, move |f| {
                        f.entity == e && f.line != Line::IcDiff
                    })
                    .variance
                    .cents(),
                )
            })
            .collect();
        deltas.push((
            "IC_DIFF".into(),
            self.figures(Mode::Consolidated, |f| f.line == Line::IcDiff)
                .variance
                .cents(),
        ));
        self.waterfall(deltas, 8)
    }

    fn top_variances(&self, favorable: bool) -> Vec<VarianceItem> {
        let mut items = Vec::new();
        for (account, def) in data::ACCOUNTS.iter().enumerate() {
            if def.code == data::IC_REVENUE_ACCOUNT || def.code == data::IC_CHARGE_ACCOUNT {
                continue;
            }
            for (entity, e) in ENTITIES.iter().enumerate() {
                let fig = self.figures(Mode::Aggregated, move |f| {
                    f.line == Line::Account(account) && f.entity == entity
                });
                if fig.budget.is_zero() || fig.favorable != favorable || fig.variance.is_zero() {
                    continue;
                }
                items.push(VarianceItem {
                    account_code: def.code.to_owned(),
                    entity_code: e.code.to_owned(),
                    figures: fig,
                });
            }
        }
        items.sort_by_key(|i| std::cmp::Reverse(i.figures.variance.cents().abs()));
        items.truncate(5);
        items
    }

    fn heatmap(&self) -> Vec<HeatCell> {
        let mut cells = Vec::new();
        for (entity, e) in ENTITIES.iter().enumerate() {
            for fam in Family::ALL {
                let figures = self.figures(Mode::Aggregated, move |f| {
                    f.entity == entity && family_of(f.line) == Some(fam)
                });
                if figures.budget.is_zero() && figures.actual.is_zero() {
                    continue;
                }
                cells.push(HeatCell {
                    entity_code: e.code.to_owned(),
                    family: fam,
                    figures,
                });
            }
        }
        cells
    }

    fn reciprocity(&self) -> Vec<Reciprocity> {
        let revenue = account_index(data::IC_REVENUE_ACCOUNT);
        let charge = account_index(data::IC_CHARGE_ACCOUNT);
        let seller = entity_index("HO");
        ["UA", "UB", "CC"]
            .iter()
            .map(|code| {
                let buyer = entity_index(code);
                let rev = self
                    .cube
                    .sum(Mode::Aggregated, Version::Actual, CURRENT_FY, YTD, move |f| {
                        f.entity == seller && f.partner == Some(buyer) && f.line == Line::Account(revenue)
                    });
                let chg = -self
                    .cube
                    .sum(Mode::Aggregated, Version::Actual, CURRENT_FY, YTD, move |f| {
                        f.entity == buyer && f.partner == Some(seller) && f.line == Line::Account(charge)
                    });
                Reciprocity {
                    seller_code: "HO".into(),
                    buyer_code: (*code).to_owned(),
                    revenue_declared: Money::from_cents(rev),
                    charge_declared: Money::from_cents(chg),
                    difference: Money::from_cents(rev - chg),
                    matched: (rev - chg).abs() <= 100_000, // 1 000 MAD tolerance
                }
            })
            .collect()
    }

    fn revenue_trend(&self) -> Vec<TrendPoint> {
        let revenue = |f: &Fact| family_of(f.line) == Some(Family::Revenue);
        rolling_months()
            .into_iter()
            .map(|(fy, m)| TrendPoint {
                period: period(fy, m),
                actual: Money::from_cents(self.cube.sum(
                    Mode::Consolidated,
                    Version::Actual,
                    fy,
                    m..=m,
                    revenue,
                )),
                budget: Money::from_cents(self.cube.sum(
                    Mode::Consolidated,
                    Version::Budget,
                    fy,
                    m..=m,
                    revenue,
                )),
                prior: Money::from_cents(if fy == CURRENT_FY {
                    self.cube
                        .sum(Mode::Consolidated, Version::Actual, PRIOR_FY, m..=m, revenue)
                } else {
                    0
                }),
            })
            .collect()
    }

    // ----- Structure ----------------------------------------------------------

    pub fn structure(&self) -> Structure {
        let annual = |filter: &dyn Fn(&Fact) -> bool, income: bool| -> Money {
            Money::from_cents(
                self.cube
                    .sum(Mode::Aggregated, Version::Budget, CURRENT_FY, 0..=11, |f| {
                        filter(f) && family_of(f.line).is_some_and(|fam| fam.is_income() == income)
                    }),
            )
        };
        let entities = ENTITIES
            .iter()
            .enumerate()
            .map(|(e, def)| EntityView {
                code: def.code.to_owned(),
                name: def.name.to_owned(),
                short_name: def.short_name.to_owned(),
                sector: def.sector,
                currency: "MAD".into(),
                fy_start_month: u32::from(def.fy_start_month),
                ownership_bps: def.ownership_bps as i32,
                city: def.city.to_owned(),
                budget_revenue: annual(&|f| f.entity == e, true),
                budget_charges: annual(&|f| f.entity == e, false),
                bus: BUS
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| b.entity == def.code)
                    .map(|(bu, b)| BuView {
                        code: b.code.to_owned(),
                        name: b.name.to_owned(),
                        budget_type: b.budget_type,
                        role: b.role,
                        activity: b.activity.to_owned(),
                        owner: b.owner.to_owned(),
                        budget_revenue: annual(&|f| f.bu == bu, true),
                        budget_charges: annual(&|f| f.bu == bu, false),
                    })
                    .collect(),
            })
            .collect();
        Structure {
            holding_name: data::HOLDING_NAME.to_owned(),
            currency: "MAD".into(),
            entities,
            activities: vec![
                "HEALTH_TRAINING".into(),
                "ENGINEERING_BUSINESS".into(),
                "CARE".into(),
                "SUPPORT".into(),
            ],
            campuses: vec!["Casablanca".into(), "Rabat".into()],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cents(rows: &[PnlRow], id: &str) -> Figures {
        rows.iter().find(|r| r.id == id).map(|r| r.figures).unwrap()
    }

    #[test]
    fn periods_follow_the_fiscal_calendar() {
        assert_eq!(period(1, 0), "2026-09");
        assert_eq!(period(1, 6), "2027-03");
        assert_eq!(period(0, 11), "2026-08");
    }

    #[test]
    fn children_sum_to_their_parent() {
        // Invariant 1: Σ BU = entity, Σ entities = account, Σ accounts = family.
        let cube = Cube::generate();
        let pnl = Views::new(&cube).pnl();
        for rows in [&pnl.aggregated, &pnl.consolidated] {
            for parent in rows.iter().filter(|r| r.has_children) {
                let children: Vec<_> = rows
                    .iter()
                    .filter(|r| r.parent_id.as_deref() == Some(&parent.id))
                    .collect();
                let actual: i64 = children.iter().map(|c| c.figures.actual.cents()).sum();
                let budget: i64 = children.iter().map(|c| c.figures.budget.cents()).sum();
                assert_eq!(actual, parent.figures.actual.cents(), "{}", parent.id);
                assert_eq!(budget, parent.figures.budget.cents(), "{}", parent.id);
            }
        }
    }

    #[test]
    fn net_result_is_identical_in_both_modes() {
        let cube = Cube::generate();
        let pnl = Views::new(&cube).pnl();
        assert_eq!(
            cents(&pnl.aggregated, "S:NET_RESULT"),
            cents(&pnl.consolidated, "S:NET_RESULT")
        );
        let gap = cents(&pnl.consolidated, "SYS:IC_DIFF");
        assert!(gap.actual.cents() > 0 && gap.budget.is_zero());
        assert!(pnl.aggregated.iter().all(|r| r.id != "SYS:IC_DIFF"));
    }

    #[test]
    fn coverage_isolates_incomplete_bus() {
        let cube = Cube::generate();
        let cov = Views::new(&cube).coverage();
        assert_eq!(cov.total_bus, 9);
        assert_eq!(cov.complete_bus, 7);
        assert_eq!(cov.charges_only.len(), 1);
        assert_eq!(cov.charges_only[0].bu_code, "SC");
        assert_eq!(cov.products_only[0].bu_code, "COM");
        assert!(cov.unallocated_costs.is_negative());
    }

    #[test]
    fn waterfalls_bridge_budget_to_actual() {
        let cube = Cube::generate();
        let summary = Views::new(&cube).summary();
        for steps in [&summary.waterfall_by_family, &summary.waterfall_by_entity] {
            let start = steps.first().unwrap().amount.cents();
            let end = steps.last().unwrap().amount.cents();
            let deltas: i64 = steps
                .iter()
                .filter(|s| s.kind == StepKind::Delta)
                .map(|s| s.amount.cents())
                .sum();
            assert_eq!(start + deltas, end);
            assert!(steps.len() <= 10);
        }
    }

    #[test]
    fn summary_tells_the_demo_stories() {
        let cube = Cube::generate();
        let summary = Views::new(&cube).summary();
        assert_eq!(summary.kpis.len(), 6);
        let personnel = summary.kpis.iter().find(|k| k.code == "PERSONNEL").unwrap();
        assert!(!personnel.favorable, "payroll overrun");
        assert!(summary
            .reciprocity
            .iter()
            .any(|r| !r.matched && r.buyer_code == "CC"));
        assert!(summary.reciprocity.iter().filter(|r| r.matched).count() == 2);
        assert_eq!(summary.top_unfavorable.len(), 5);
        assert!(summary.top_unfavorable.iter().all(|i| !i.figures.favorable));
        assert_eq!(summary.revenue_trend.len(), 12);
    }

    #[test]
    fn drill_lines_trace_back_to_sources() {
        // Invariant 8: each figure has its source lines; they sum to it.
        let cube = Cube::generate();
        let pnl = Views::new(&cube).pnl();
        for drill in &pnl.drills {
            let row = pnl
                .aggregated
                .iter()
                .find(|r| r.id == format!("A:{}", drill.account_code))
                .unwrap();
            let sources: i64 = drill.sources.iter().map(|s| s.amount.cents()).sum();
            assert_eq!(sources, row.figures.actual.cents(), "{}", drill.account_code);
        }
    }
}
