//! EX-D01: executive summary — key indicators with their 12-month
//! sparklines, a waterfall from the reference to the compared result, the
//! top variances and a generated message title.

use std::collections::BTreeMap;

use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use super::super::allocate::driver_weight;
use super::super::analysis::variance_bps;
use super::super::dataset::{format_period, parse_period, Prepared};
use super::super::rows::Query;
use super::super::types::{Dim, EngineWarning, MarginCoverage, LINE_ALLOCATED, LINE_IC_DIFF};
use super::super::{consolidate, invalid};
use super::flows::{result_flows, ResultFlows};
use super::message::Headline;
use super::sources::{collect, SourceInfo};
use super::statement::{build, line_code, main_driver, Sums};
use super::{system_after, DashboardRequest, BALANCES};
use crate::error::AppError;
use crate::security::permissions::Scope;

/// At most this many steps between the start and the end of a waterfall;
/// the rest is grouped in « Others » (DESIGN §6.6).
pub const WATERFALL_STEPS: usize = 8;
pub const TOP_VARIANCES: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum IndicatorUnit {
    /// Cents.
    Money,
    /// Basis points (variance in basis points of percentage).
    Percent,
    /// Cents per unit of a driver.
    MoneyPerUnit,
}

/// A key indicator card (DESIGN §5). Values are shown as read: charges as
/// positive magnitudes, `favorable` carries the reading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiCard {
    /// `REVENUE`, `EBITDA`, `PERSONNEL`, `NET_RESULT`, `EBITDA_MARGIN`,
    /// `PAYROLL_RATIO` or `PER_UNIT`.
    pub code: String,
    pub unit: IndicatorUnit,
    /// Statement row behind the indicator (drill-down, EX-D10).
    pub line: String,
    /// Account and driver of a `PER_UNIT` indicator.
    pub account: Option<String>,
    pub driver: Option<String>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub reference: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub compare: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub variance: Option<i64>,
    pub variance_bps: Option<i32>,
    pub favorable: bool,
    /// The margin is computed on BUs with income and charges only: some
    /// BUs of the perimeter have one of them only (CLAUDE.md §6.6).
    pub partial_coverage: bool,
    #[cfg_attr(feature = "ts", ts(type = "(number | null)[]"))]
    pub spark_reference: Vec<Option<i64>>,
    #[cfg_attr(feature = "ts", ts(type = "(number | null)[]"))]
    pub spark_compare: Vec<Option<i64>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum BridgeStepKind {
    Start,
    Delta,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BridgeStep {
    /// `REFERENCE`, `COMPARE`, `OTHERS`, a family, a system line or an
    /// entity code.
    pub code: String,
    pub kind: BridgeStepKind,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TopVariance {
    pub family: String,
    pub account: String,
    pub entity: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reference: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub compare: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variance: i64,
    pub variance_bps: Option<i32>,
    pub favorable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SummaryReport {
    pub currency: String,
    pub reference: String,
    pub compare: String,
    pub headline: Headline,
    pub kpis: Vec<KpiCard>,
    /// Months of the sparklines (the fiscal year, at most 12).
    pub spark_periods: Vec<String>,
    pub waterfall_by_line: Vec<BridgeStep>,
    pub waterfall_by_entity: Vec<BridgeStep>,
    /// Flows from the income to the net result (compared version).
    pub flows: ResultFlows,
    pub top_unfavorable: Vec<TopVariance>,
    pub top_favorable: Vec<TopVariance>,
    pub coverage: Option<MarginCoverage>,
    pub warnings: Vec<EngineWarning>,
    pub sources: SourceInfo,
}

/// Value of a statement line from the sums of families and system lines.
pub(super) fn line_value(by_line: &BTreeMap<String, i64>, line: &str) -> i64 {
    let get = |id: String| by_line.get(&id).copied().unwrap_or(0);
    if let Some(balance) = line.strip_prefix("S:") {
        let mut total: i64 = 0;
        for (code, families) in BALANCES {
            for f in families.iter() {
                total = total.saturating_add(get(format!("F:{f}")));
                if let Some(s) = system_after(f) {
                    total = total.saturating_add(get(format!("SYS:{s}")));
                }
            }
            if code == balance {
                break;
            }
        }
        return total;
    }
    get(line.to_owned())
}

pub(super) fn ratio_bps(num: i64, den: i64) -> Option<i64> {
    if den == 0 {
        return None;
    }
    let r = Decimal::from(num).checked_mul(Decimal::from(10_000))? / Decimal::from(den);
    i64::try_from(r.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)).ok()
}

/// Per month: line id (`F:X`, `SYS:X`) → cents, for each version.
type Monthly = BTreeMap<i32, [BTreeMap<String, i64>; 2]>;

struct Context<'a> {
    data: &'a Prepared,
    q: Query,
    /// Line id → [reference, compare] over the analysed months.
    totals: [BTreeMap<String, i64>; 2],
    /// Account → [reference, compare].
    accounts: BTreeMap<String, [i64; 2]>,
    monthly: Monthly,
    months: Vec<i32>,
    /// Last month shown for the compared version (actuals stop there).
    last_compare: Option<i32>,
    partial: bool,
}

impl Context<'_> {
    fn spark(
        &self,
        f: impl Fn(&BTreeMap<String, i64>) -> Option<i64>,
    ) -> (Vec<Option<i64>>, Vec<Option<i64>>) {
        let mut r = Vec::new();
        let mut c = Vec::new();
        for m in &self.months {
            let lines = self.monthly.get(m);
            r.push(lines.and_then(|l| f(&l[0])));
            c.push(if self.last_compare.is_some_and(|last| *m > last) {
                None
            } else {
                lines.and_then(|l| f(&l[1]))
            });
        }
        (r, c)
    }

    fn card(
        &self,
        code: &str,
        unit: IndicatorUnit,
        line: &str,
        values: [Option<i64>; 2],
        better_up: bool,
    ) -> KpiCard {
        let variance = match values {
            [Some(r), Some(c)] => Some(c.saturating_sub(r)),
            _ => None,
        };
        let variance_bps = match (unit, values[0], variance) {
            (IndicatorUnit::Percent, ..) => None,
            (_, Some(r), Some(v)) => variance_bps(r, v),
            _ => None,
        };
        KpiCard {
            code: code.to_owned(),
            unit,
            line: line.to_owned(),
            account: None,
            driver: None,
            reference: values[0],
            compare: values[1],
            variance,
            variance_bps,
            favorable: variance.is_none_or(|v| (v >= 0) == better_up || v == 0),
            partial_coverage: false,
            spark_reference: Vec::new(),
            spark_compare: Vec::new(),
        }
    }

    /// Money indicator on a statement line; charges read as magnitudes.
    fn money(&self, code: &str, line: &str, charge: bool) -> KpiCard {
        let sign = if charge { -1 } else { 1 };
        let read = |m: &BTreeMap<String, i64>| line_value(m, line).saturating_mul(sign);
        let mut card = self.card(
            code,
            IndicatorUnit::Money,
            line,
            [Some(read(&self.totals[0])), Some(read(&self.totals[1]))],
            !charge,
        );
        (card.spark_reference, card.spark_compare) = self.spark(|m| Some(read(m)));
        card
    }

    /// Ratio of two lines in basis points (EBITDA margin, payroll ratio).
    fn ratio(&self, code: &str, num: &str, den: &str, better_up: bool) -> KpiCard {
        // A charge (family) reads as a magnitude, a balance keeps its sign.
        let read = |m: &BTreeMap<String, i64>| {
            let n = line_value(m, num);
            ratio_bps(
                if num.starts_with("F:") {
                    n.saturating_abs()
                } else {
                    n
                },
                line_value(m, den),
            )
        };
        let mut card = self.card(
            code,
            IndicatorUnit::Percent,
            num,
            [read(&self.totals[0]), read(&self.totals[1])],
            better_up,
        );
        (card.spark_reference, card.spark_compare) = self.spark(read);
        card.partial_coverage = self.partial;
        card
    }

    /// Driver quantity (hundredths) of the perimeter, for a version index.
    fn quantity(&self, version: usize, driver: u32, months: (i32, i32)) -> Decimal {
        let Some(&v) = self.q.versions.get(version) else {
            return Decimal::ZERO;
        };
        self.q
            .bu_in
            .iter()
            .enumerate()
            .filter(|(_, inside)| **inside)
            .map(|(bu, _)| {
                driver_weight(
                    self.data,
                    v,
                    u32::try_from(bu).unwrap_or(u32::MAX),
                    driver,
                    self.q.window(v, months),
                )
            })
            .sum()
    }

    /// Amount per driver unit of the first account linked to a driver
    /// (average tuition per student…), in cents.
    fn per_unit(&self, account: &str, driver: &str) -> Option<KpiCard> {
        let d = *self.data.driver_ix.get(driver)?;
        let per = |cents: i64, qty: Decimal| -> Option<i64> {
            if qty.is_zero() {
                return None;
            }
            let x = Decimal::from(cents).checked_mul(Decimal::from(100))? / qty;
            i64::try_from(x.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)).ok()
        };
        let amounts = self.accounts.get(account)?;
        let income = self
            .data
            .settings
            .accounts
            .iter()
            .find(|a| a.code == account)
            .is_some_and(|a| a.nature == "PRODUIT");
        let sign = if income { 1 } else { -1 };
        let range = (self.q.from, self.q.to);
        let values = [
            per(amounts[0].saturating_mul(sign), self.quantity(0, d, range)),
            per(amounts[1].saturating_mul(sign), self.quantity(1, d, range)),
        ];
        values[1]?;
        let mut card = self.card(
            "PER_UNIT",
            IndicatorUnit::MoneyPerUnit,
            &format!("A:{account}"),
            values,
            income,
        );
        card.account = Some(account.to_owned());
        card.driver = Some(driver.to_owned());
        let monthly_account = |m: i32, v: usize| -> i64 {
            self.monthly
                .get(&m)
                .and_then(|l| l[v].get(&format!("A:{account}")).copied())
                .unwrap_or(0)
                .saturating_mul(sign)
        };
        for m in &self.months {
            card.spark_reference
                .push(per(monthly_account(*m, 0), self.quantity(0, d, (*m, *m))));
            card.spark_compare
                .push(if self.last_compare.is_some_and(|last| *m > last) {
                    None
                } else {
                    per(monthly_account(*m, 1), self.quantity(1, d, (*m, *m)))
                });
        }
        Some(card)
    }
}

/// Steps from a start to an end, the largest first, « Others » beyond
/// [`WATERFALL_STEPS`]; any residual goes to « Others » so that the steps
/// always add up.
pub(super) fn waterfall(start: i64, end: i64, mut deltas: Vec<(String, i64)>) -> Vec<BridgeStep> {
    deltas.retain(|(_, v)| *v != 0);
    deltas.sort_by(|a, b| b.1.unsigned_abs().cmp(&a.1.unsigned_abs()).then(a.0.cmp(&b.0)));
    let mut steps = vec![BridgeStep {
        code: "REFERENCE".into(),
        kind: BridgeStepKind::Start,
        amount: start,
    }];
    let mut shown: i64 = 0;
    for (code, v) in deltas.iter().take(WATERFALL_STEPS) {
        shown = shown.saturating_add(*v);
        steps.push(BridgeStep {
            code: code.clone(),
            kind: BridgeStepKind::Delta,
            amount: *v,
        });
    }
    let others = end.saturating_sub(start).saturating_sub(shown);
    if others != 0 {
        steps.push(BridgeStep {
            code: "OTHERS".into(),
            kind: BridgeStepKind::Delta,
            amount: others,
        });
    }
    steps.push(BridgeStep {
        code: "COMPARE".into(),
        kind: BridgeStepKind::End,
        amount: end,
    });
    steps
}

fn top(rows: &[TopVariance], favorable: bool) -> Vec<TopVariance> {
    let mut list: Vec<TopVariance> = rows
        .iter()
        .filter(|r| r.variance != 0 && r.favorable == favorable)
        .cloned()
        .collect();
    list.sort_by(|a, b| {
        b.variance
            .unsigned_abs()
            .cmp(&a.variance.unsigned_abs())
            .then(a.account.cmp(&b.account))
            .then(a.entity.cmp(&b.entity))
    });
    list.truncate(TOP_VARIANCES);
    list
}

/// The engine keys a system line by its own code as family.
pub(super) fn is_system(family: &str) -> bool {
    family == LINE_IC_DIFF || family == LINE_ALLOCATED
}

/// Row id of a family or system line of the engine.
pub(super) fn line_id(family: &str, account: &str) -> String {
    if is_system(family) {
        format!("SYS:{account}")
    } else {
        format!("F:{family}")
    }
}

/// Executive summary of the dashboard filters (EX-D01).
pub fn summary_report(
    data: &Prepared,
    req: &DashboardRequest,
    scope: &Scope,
) -> Result<SummaryReport, AppError> {
    if req.reference == req.compare {
        return Err(invalid("consolidation.errors.versions", req.compare.clone()));
    }
    let versions = vec![req.reference.clone(), req.compare.clone()];
    let cube = consolidate(
        data,
        &req.query(
            versions.clone(),
            vec![Dim::Family, Dim::Account, Dim::Entity, Dim::Bu],
        ),
        scope,
    )?;
    let q = Query::new(data, &req.query(versions.clone(), vec![]), scope)?;

    let mut totals: [BTreeMap<String, i64>; 2] = Default::default();
    let mut accounts: BTreeMap<String, [i64; 2]> = BTreeMap::new();
    let mut by_entity: BTreeMap<String, i64> = BTreeMap::new();
    let mut account_entity: BTreeMap<(String, String, String), Sums> = BTreeMap::new();
    let mut leaves = BTreeMap::new();
    for c in &cube.cells {
        let at = |i: usize| c.key.get(i).cloned().unwrap_or_default();
        let (family, account, entity, bu) = (at(0), at(1), at(2), at(3));
        let r = c.values.first().copied().unwrap_or(0);
        let v = c.values.get(1).copied().unwrap_or(0);
        let id = line_id(&family, &account);
        for (i, x) in [r, v].into_iter().enumerate() {
            let e = totals[i].entry(id.clone()).or_default();
            *e = e.saturating_add(x);
            let a = accounts.entry(account.clone()).or_default();
            a[i] = a[i].saturating_add(x);
        }
        let e = by_entity.entry(entity.clone()).or_default();
        *e = e.saturating_add(v.saturating_sub(r));
        let s = account_entity
            .entry((family.clone(), account.clone(), entity.clone()))
            .or_default();
        s.reference = s.reference.saturating_add(r);
        s.compare = s.compare.saturating_add(v);
        leaves.insert(
            (family, account, entity, bu),
            Sums {
                reference: r,
                compare: v,
                prior: 0,
            },
        );
    }

    // Months of the sparklines: the fiscal year, at most 12 months.
    let fy_from = parse_period(&req.fiscal_from)
        .ok_or_else(|| invalid("consolidation.errors.period", req.fiscal_from.clone()))?;
    let fy_to = parse_period(&req.fiscal_to)
        .ok_or_else(|| invalid("consolidation.errors.period", req.fiscal_to.clone()))?
        .min(fy_from + 11);
    if fy_to < fy_from {
        return Err(invalid(
            "consolidation.errors.range",
            format!("{}..{}", req.fiscal_from, req.fiscal_to),
        ));
    }
    let mut spark_query = req.query(versions, vec![Dim::Family, Dim::Account, Dim::Period]);
    spark_query.from = format_period(fy_from);
    spark_query.to = format_period(fy_to);
    let spark = consolidate(data, &spark_query, scope)?;
    let mut monthly: Monthly = BTreeMap::new();
    let mut last_compare: Option<i32> = None;
    for c in &spark.cells {
        let at = |i: usize| c.key.get(i).cloned().unwrap_or_default();
        let Some(m) = parse_period(&at(2)) else {
            continue;
        };
        let lines = monthly.entry(m).or_default();
        for (i, x) in c.values.iter().take(2).enumerate() {
            for id in [line_id(&at(0), &at(1)), format!("A:{}", at(1))] {
                let e = lines[i].entry(id).or_default();
                *e = e.saturating_add(*x);
            }
        }
        if c.values.get(1).is_some_and(|v| *v != 0) {
            last_compare = last_compare.max(Some(m));
        }
    }
    let compare_is_actual = data
        .settings
        .versions
        .iter()
        .any(|v| v.code == req.compare && v.kind == "REALISE");

    let coverage = cube.coverage.iter().find(|c| c.version == req.compare).cloned();
    let partial = coverage
        .as_ref()
        .is_some_and(|c| !c.charges_only.is_empty() || !c.revenue_only.is_empty());
    let ctx = Context {
        data,
        q,
        totals,
        accounts,
        monthly,
        months: (fy_from..=fy_to).collect(),
        last_compare: if compare_is_actual { last_compare } else { None },
        partial,
    };

    let mut kpis = vec![
        ctx.money("REVENUE", "F:REVENUE", false),
        ctx.money("EBITDA", "S:EBITDA", false),
        ctx.money("PERSONNEL", "F:PERSONNEL", true),
        ctx.money("NET_RESULT", "S:NET_RESULT", false),
        ctx.ratio("EBITDA_MARGIN", "S:EBITDA", "F:REVENUE", true),
    ];
    // Sector indicator: the first account of the chart linked to a driver
    // with figures, else the payroll ratio.
    let linked = data
        .settings
        .accounts
        .iter()
        .filter_map(|a| Some((a.code.as_str(), a.driver.as_deref()?)))
        .find_map(|(a, d)| ctx.per_unit(a, d));
    kpis.push(linked.unwrap_or_else(|| ctx.ratio("PAYROLL_RATIO", "F:PERSONNEL", "F:REVENUE", false)));

    let lines = build(data, &leaves, false, None);
    let net = lines.by_line.get("S:NET_RESULT").copied().unwrap_or_default();
    let net_variance = net.compare.saturating_sub(net.reference);
    let deltas: Vec<(String, i64)> = lines
        .by_line
        .iter()
        .filter(|(id, _)| !id.starts_with("S:"))
        .map(|(id, s)| (line_code(id).to_owned(), s.compare.saturating_sub(s.reference)))
        .collect();
    let rows: Vec<TopVariance> = account_entity
        .iter()
        .filter(|((family, ..), _)| !is_system(family))
        .map(|((family, account, entity), s)| {
            let variance = s.compare.saturating_sub(s.reference);
            TopVariance {
                family: family.clone(),
                account: account.clone(),
                entity: entity.clone(),
                reference: s.reference,
                compare: s.compare,
                variance,
                variance_bps: variance_bps(s.reference, variance),
                favorable: variance >= 0,
            }
        })
        .collect();

    let mut headline = Headline::new(match net_variance {
        0 => "dashboard.summary.headline.inLine",
        v if v > 0 => "dashboard.summary.headline.above",
        _ => "dashboard.summary.headline.below",
    })
    .money("variance", net_variance.saturating_abs())
    .bps(
        "pct",
        variance_bps(net.reference, net_variance)
            .unwrap_or(0)
            .saturating_abs(),
    )
    .version("reference", &req.reference);
    if let Some((id, _)) = main_driver(&lines.by_line, net_variance) {
        let code = line_code(&id).to_owned();
        headline = headline.line("driver", &code);
        headline.key.push_str("Driver");
        // The entity that weighs most on that line, in the same direction.
        let entity = rows
            .iter()
            .filter(|r| line_id(&r.family, &r.account) == id)
            .fold(BTreeMap::<&str, i64>::new(), |mut acc, r| {
                let e = acc.entry(r.entity.as_str()).or_default();
                *e = e.saturating_add(r.variance);
                acc
            })
            .into_iter()
            .filter(|(_, v)| *v != 0 && (*v > 0) == (net_variance > 0))
            .max_by_key(|(_, v)| v.unsigned_abs());
        if let Some((e, _)) = entity {
            headline = headline.entity("entity", e);
            headline.key.push_str("Entity");
        }
    }

    let entity_deltas: Vec<(String, i64)> = by_entity.into_iter().collect();
    Ok(SummaryReport {
        currency: cube.currency.clone(),
        reference: req.reference.clone(),
        compare: req.compare.clone(),
        headline,
        kpis,
        spark_periods: ctx.months.iter().map(|m| format_period(*m)).collect(),
        waterfall_by_line: waterfall(net.reference, net.compare, deltas),
        waterfall_by_entity: waterfall(net.reference, net.compare, entity_deltas),
        flows: result_flows(&lines.by_line),
        top_unfavorable: top(&rows, false),
        top_favorable: top(&rows, true),
        coverage,
        warnings: cube.warnings,
        sources: collect(data, &ctx.q),
    })
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn waterfall_steps_always_add_up_and_group_the_rest() {
        let deltas: Vec<(String, i64)> = (1..=11).map(|i| (format!("L{i}"), i * 10)).collect();
        let total: i64 = deltas.iter().map(|d| d.1).sum();
        let steps = waterfall(1_000, 1_000 + total + 7, deltas);
        assert_eq!(steps.first().map(|s| s.kind), Some(BridgeStepKind::Start));
        assert_eq!(steps.last().map(|s| s.amount), Some(1_000 + total + 7));
        // 8 largest, then « Others » (3 smallest + residual of 7).
        assert_eq!(steps.len(), 1 + WATERFALL_STEPS + 1 + 1);
        assert_eq!(steps[1].code, "L11");
        let others = steps.iter().find(|s| s.code == "OTHERS").map(|s| s.amount);
        assert_eq!(others, Some(10 + 20 + 30 + 7));
        let sum: i64 = steps
            .iter()
            .filter(|s| s.kind == BridgeStepKind::Delta)
            .map(|s| s.amount)
            .sum();
        assert_eq!(1_000 + sum, 1_000 + total + 7);
    }

    #[test]
    fn balances_include_the_system_lines_placed_among_their_families() {
        let m: BTreeMap<String, i64> = [
            ("F:REVENUE", 1_000),
            ("F:PURCHASES", -100),
            ("SYS:IC_DIFF", -5),
            ("F:PERSONNEL", -400),
            ("SYS:ALLOCATED", -50),
            ("F:INCOME_TAX", -45),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect();
        assert_eq!(line_value(&m, "S:VALUE_ADDED"), 895);
        assert_eq!(line_value(&m, "S:EBITDA"), 495);
        assert_eq!(line_value(&m, "S:OPERATING_RESULT"), 445);
        assert_eq!(line_value(&m, "S:NET_RESULT"), 400);
        assert_eq!(line_value(&m, "F:PERSONNEL"), -400);
    }

    #[test]
    fn ratios_are_rounded_and_undefined_on_zero() {
        assert_eq!(ratio_bps(1, 3), Some(3_333));
        assert_eq!(ratio_bps(2, 3), Some(6_667));
        assert_eq!(ratio_bps(5, 0), None);
    }
}
