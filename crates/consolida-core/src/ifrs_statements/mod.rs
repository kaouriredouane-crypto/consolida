//! Consolidated IFRS statements (v1.9.2): statement of financial position
//! and statement of profit or loss by nature (IAS 1), statement of
//! comprehensive income, and the bridge from the CGNC statutory
//! consolidation to IFRS, restatement by restatement.
//!
//! - The restatements retained (validated, or every one not rejected in a
//!   simulation) are added to the books of their entity before the
//!   statutory consolidation runs again, so that the minorities bear their
//!   share of each restatement at the percentage of interest (IFRS 10 §B94)
//!   and an entity accounted for by the equity method carries it in its
//!   share of equity.
//! - IFRS 3: the goodwill is no longer amortized (IFRS 3 §B63, IAS 36 §10);
//!   the amortization of the period and of the comparative year (the date
//!   of transition, IFRS 1 §6) is reversed, the amortization before stays
//!   (IFRS 1 C4(g)). A negative goodwill goes to the reserves (IFRS 3 §34).
//! - The bridge runs the consolidation once per standard, cumulatively, so
//!   that its rows add up exactly to the difference between the CGNC and
//!   the IFRS figures.
//! - The other comprehensive income is the remeasurement of the defined
//!   benefit obligation (account 1158 of the restatements, net of its
//!   deferred tax); its minority share follows the percentage of interest.
//!   It also holds the translation differences of the period (IAS 21 §39,
//!   items that may be reclassified, IAS 1 §82A), group and minority
//!   shares (owner's review of 11/12/2026).

mod bridge;
pub mod defs;
mod equity;
mod flows;

#[cfg(test)]
mod flows_tests;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use rust_decimal::Decimal;

use crate::balance::{BalanceRowKind, Entry};
use crate::ifrs::{part, RLine, Standard, OCI};
use crate::statements::StatementLevel;
use crate::statutory::{self, Link, Outcome, PerimeterRow, StatutoryError};

pub use bridge::{Bridge, BridgeRow, BridgeStep};
pub use defs::Line;
pub use equity::{changes_in_equity, EquityRow, COLUMNS as EQUITY_COLUMNS};
pub use flows::{cash_flows, value_of};

/// One row of an IFRS statement, as shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// i18n key under `ifrsStatements.rows`.
    pub key: &'static str,
    pub level: StatementLevel,
    /// Dedicated line, hidden when empty.
    pub optional: bool,
    pub cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Statements {
    pub assets: Vec<Row>,
    pub equity_liabilities: Vec<Row>,
    pub income: Vec<Row>,
    pub comprehensive: Vec<Row>,
    pub unmapped: Vec<String>,
    /// Other comprehensive income behind `comprehensive`.
    pub oci: Oci,
}

/// Other comprehensive income of the period, as credits counted positive:
/// (total integrated, minority share) of each component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Oci {
    /// Remeasurements of the defined benefit obligation (IAS 19).
    pub remeasurements: (i64, i64),
    /// Translation differences (IAS 21 §39).
    pub translation: (i64, i64),
}

impl Oci {
    pub fn total(&self) -> i64 {
        self.remeasurements.0 + self.translation.0
    }
    pub fn minority(&self) -> i64 {
        self.remeasurements.1 + self.translation.1
    }
}

/// A restatement retained in the statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restatement {
    pub entity: String,
    pub standard: Standard,
    pub lines: Vec<RLine>,
}

pub struct Input<'a> {
    pub entities: &'a [String],
    /// Converted balances of the entities, at the closing.
    pub entries: &'a [Entry],
    pub translation: &'a BTreeMap<String, i64>,
    /// Result lines of the months before an acquisition of the year.
    pub pre_acquisition: &'a [Entry],
    pub links: &'a [Link],
    pub closing: &'a str,
    pub fiscal_start: &'a str,
    pub restatements: &'a [Restatement],
    /// Goodwill amortization of the comparative year, reversed into the
    /// opening reserves (0 for the comparative statements themselves).
    pub prior_amortization: i64,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub statements: Statements,
    pub bridge: Bridge,
    pub perimeter: Vec<PerimeterRow>,
    /// Consolidated lines after every restatement (cash flows).
    pub lines: Vec<Line>,
}

/// Figures of the group read by the bridge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Summary {
    pub equity_group: i64,
    pub result_group: i64,
    pub oci_group: i64,
    pub minority: i64,
}

fn lines_of(o: &Outcome) -> Vec<Line> {
    o.balance
        .lines
        .iter()
        .map(|((kind, code), l)| (*kind, code.clone(), l.consolidated()))
        .collect()
}

/// Translation differences of a consolidation: (total integrated,
/// minority share), credits counted positive.
fn translation_of(o: &Outcome) -> (i64, i64) {
    let group: i64 = o
        .balance
        .lines
        .iter()
        .filter(|((k, _), _)| *k == BalanceRowKind::Translation)
        .map(|(_, l)| l.consolidated())
        .sum();
    let minority: i64 = o
        .journal
        .iter()
        .filter(|l| l.step == statutory::JournalStep::Translation && l.kind == BalanceRowKind::Minority)
        .map(|l| l.cents)
        .sum();
    (-(group + minority), -minority)
}

/// Other comprehensive income of the restatements: (total integrated,
/// minority share).
fn oci_of(restatements: &[&Restatement], perimeter: &[PerimeterRow]) -> (i64, i64) {
    let mut by_entity: BTreeMap<&str, i64> = BTreeMap::new();
    for r in restatements {
        let v: i64 = r.lines.iter().filter(|l| l.code == OCI).map(|l| -l.cents).sum();
        *by_entity.entry(r.entity.as_str()).or_default() += v;
    }
    let bps = |v: u32| Decimal::from(v) / Decimal::from(10_000);
    let (mut total, mut minority) = (0, 0);
    for (entity, oci) in by_entity {
        let Some(p) = perimeter.iter().find(|p| p.entity == entity) else {
            continue;
        };
        if p.factor_bps == 0 {
            continue;
        }
        total += part(Decimal::from(oci) * bps(p.factor_bps));
        minority += part(Decimal::from(oci) * bps(p.factor_bps.saturating_sub(p.interest_bps)));
    }
    (total, minority)
}

pub(crate) fn value(rows: &[Row], key: &str) -> i64 {
    rows.iter().find(|r| r.key == key).map_or(0, |r| r.cents)
}

/// Builds the statements from the consolidated lines and the other
/// comprehensive income.
pub(crate) fn build(lines: &[Line], oci: Oci) -> (Statements, Summary) {
    let a = defs::amounts(lines);
    let assets = defs::assets(&a);
    let equity_liabilities = defs::equity_liabilities(&a);
    let income = defs::income(&a);
    let net = value(&income, defs::NET_RESULT);
    let minority_result = value(&income, defs::MINORITY_RESULT);
    let row = |key, level, cents| Row {
        key,
        level,
        optional: false,
        cents,
    };
    let (total, minority) = (oci.total(), oci.minority());
    let comprehensive = vec![
        row(defs::NET_RESULT, StatementLevel::Line, net),
        row("ociSection", StatementLevel::Section, 0),
        row("remeasurements", StatementLevel::Line, oci.remeasurements.0),
        Row {
            key: "translationDifferences",
            level: StatementLevel::Line,
            optional: true,
            cents: oci.translation.0,
        },
        row("totalOci", StatementLevel::Subtotal, total),
        row("totalComprehensive", StatementLevel::Total, net + total),
        row(
            "comprehensiveGroup",
            StatementLevel::Line,
            net - minority_result + total - minority,
        ),
        row(
            "comprehensiveMinority",
            StatementLevel::Line,
            minority_result + minority,
        ),
    ];
    let summary = Summary {
        equity_group: value(&equity_liabilities, defs::EQUITY_GROUP),
        result_group: value(&income, defs::GROUP_RESULT),
        oci_group: total - minority,
        minority: value(&equity_liabilities, defs::MINORITY),
    };
    (
        Statements {
            assets,
            equity_liabilities,
            income,
            comprehensive,
            unmapped: a.unmapped,
            oci,
        },
        summary,
    )
}

fn sum_kind(lines: &[Line], kind: BalanceRowKind) -> i64 {
    lines.iter().filter(|l| l.0 == kind).map(|l| l.2).sum()
}

/// IFRS 3: reverses the goodwill amortization of the period and of the
/// comparative year (capped by the accumulated amortization).
fn reverse_amortization(lines: &mut Vec<Line>, prior: i64) {
    let period = sum_kind(lines, BalanceRowKind::GoodwillAmortization).max(0);
    let accumulated = -sum_kind(lines, BalanceRowKind::GoodwillDepreciation);
    let prior = prior.clamp(0, (accumulated - period).max(0));
    if period + prior == 0 {
        return;
    }
    lines.push((
        BalanceRowKind::GoodwillDepreciation,
        String::new(),
        period + prior,
    ));
    lines.push((BalanceRowKind::GoodwillAmortization, String::new(), -period));
    lines.push((BalanceRowKind::ConsolidatedReserves, String::new(), -prior));
}

/// IAS 36: the impairments of the goodwill retained (group share), charged
/// to the result. Whether any was applied.
fn impair(lines: &mut Vec<Line>, restatements: &[Restatement]) -> bool {
    let of = |f: fn(&[crate::ifrs::RLine]) -> i64| -> i64 {
        restatements
            .iter()
            .filter(|r| r.standard == Standard::Ias36)
            .map(|r| f(&r.lines))
            .sum()
    };
    let (year, before) = (
        of(crate::ifrs::impairment::amount),
        of(crate::ifrs::impairment::opening),
    );
    if year == 0 && before == 0 {
        return false;
    }
    // The part validated in the previous fiscal years (carried forward,
    // IAS 36 §124) reduces the opening reserves, not the result.
    lines.push((
        BalanceRowKind::GoodwillDepreciation,
        String::new(),
        -(year + before),
    ));
    lines.push((BalanceRowKind::GoodwillAmortization, String::new(), year));
    lines.push((BalanceRowKind::ConsolidatedReserves, String::new(), before));
    true
}

/// IFRS 3 §34: a negative goodwill goes to the reserves.
fn reclassify_negative(lines: &mut Vec<Line>) {
    let n = sum_kind(lines, BalanceRowKind::NegativeGoodwill);
    if n == 0 {
        return;
    }
    lines.push((BalanceRowKind::NegativeGoodwill, String::new(), -n));
    lines.push((BalanceRowKind::ConsolidatedReserves, String::new(), n));
}

fn entries_of(restatements: &[&Restatement]) -> Vec<Entry> {
    restatements
        .iter()
        .flat_map(|r| {
            r.lines.iter().map(|l| Entry {
                entity: r.entity.clone(),
                code: l.code.clone(),
                partner: None,
                cents: l.cents,
            })
        })
        .collect()
}

/// Runs the statutory consolidation with the restatements retained and
/// builds the IFRS statements and the bridge.
pub fn report(input: &Input) -> Result<Report, StatutoryError> {
    let consolidate = |entries: &[Entry]| {
        statutory::consolidate(&statutory::Input {
            entities: input.entities,
            entries,
            translation: input.translation,
            pre_acquisition: input.pre_acquisition,
            links: input.links,
            closing: input.closing,
            fiscal_start: input.fiscal_start,
        })
    };
    let base = consolidate(input.entries)?;
    let perimeter = base.perimeter.clone();
    let translation = translation_of(&base);
    let with = |remeasurements| Oci {
        remeasurements,
        translation,
    };
    let (_, cgnc) = build(&lines_of(&base), with((0, 0)));
    let mut rows = Vec::new();
    let mut previous = cgnc;
    let mut entries = input.entries.to_vec();
    let mut retained: Vec<&Restatement> = Vec::new();
    let mut lines = lines_of(&base);
    for standard in Standard::ALL {
        let these: Vec<&Restatement> = input
            .restatements
            .iter()
            .filter(|r| r.standard == standard && standard != Standard::Ias36 && !r.lines.is_empty())
            .collect();
        if these.is_empty() {
            continue;
        }
        entries.extend(entries_of(&these));
        retained.extend(these);
        lines = lines_of(&consolidate(&entries)?);
        let (_, now) = build(&lines, with(oci_of(&retained, &perimeter)));
        rows.push(BridgeRow::between(BridgeStep::of(standard), &previous, &now));
        previous = now;
    }
    let oci = with(oci_of(&retained, &perimeter));
    reverse_amortization(&mut lines, input.prior_amortization);
    let (_, now) = build(&lines, oci);
    rows.push(BridgeRow::between(BridgeStep::Goodwill, &previous, &now));
    previous = now;
    if impair(&mut lines, input.restatements) {
        let (_, now) = build(&lines, oci);
        rows.push(BridgeRow::between(BridgeStep::Ias36, &previous, &now));
        previous = now;
    }
    reclassify_negative(&mut lines);
    let (statements, ifrs) = build(&lines, oci);
    rows.push(BridgeRow::between(BridgeStep::NegativeGoodwill, &previous, &ifrs));
    rows.retain(|r| !r.is_empty());
    Ok(Report {
        statements,
        bridge: Bridge::new(&cgnc, rows, &ifrs),
        perimeter,
        lines,
    })
}
