//! Consolidated trial balance (v1.5.0): one column per entity, the
//! intragroup eliminations, the group total (CLAUDE.md §6.2 and §6.3).
//!
//! Amounts are in the group currency, signed debit − credit (an asset or a
//! charge is positive, a liability or a product negative), so that a
//! balanced trial balance sums to zero. For each pair of entities and each
//! side of the statements (balance sheet, result), the reconciled amount
//! `min(|a|, |b|)` of two opposite balances is eliminated; what remains on
//! either side is moved to the line « Écart de réciprocité », never
//! absorbed. Eliminations sum to zero: the group total is unchanged.

pub mod chart;

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::money::{allocate_largest_remainder, Money};

/// One balance of an entity, already converted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub entity: String,
    /// CGNC account number (digits); empty: « à classer ».
    pub code: String,
    /// Partner entity of an intragroup balance.
    pub partner: Option<String>,
    pub cents: i64,
}

/// Kind of a line of the balance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum BalanceRowKind {
    Account,
    /// Lines of the result not mapped to a CGNC account.
    Unclassified,
    /// Reciprocity gap of the intragroup balance-sheet balances.
    SheetGap,
    /// Reciprocity gap of the intragroup flows of the result.
    ResultGap,
    /// Translation difference of the entities in another currency.
    Translation,
    /// Statutory consolidation (v1.9.0): positive goodwill of a holding
    /// link (an asset, gross).
    Goodwill,
    /// Negative goodwill, net of its reversals (a liability).
    NegativeGoodwill,
    /// Accumulated amortization of a positive goodwill (a credit).
    GoodwillDepreciation,
    /// Shares of the entities accounted for by the equity method.
    EquityMethod,
    /// Group share of the reserves earned since the acquisitions.
    ConsolidatedReserves,
    /// Minority interests (reserves and result), a credit.
    Minority,
    /// Amortization of the goodwill of the period (a charge).
    GoodwillAmortization,
    /// Share of the results of the equity-method entities (a product).
    EquityMethodResult,
    /// Minority share of the consolidated result (a charge of the CPC).
    MinorityResult,
}

impl BalanceRowKind {
    /// Whether a line of this kind belongs to the balance sheet.
    pub fn is_sheet(self, code: &str) -> bool {
        match self {
            Self::Account => side_of(code) == BalanceSide::Sheet,
            Self::SheetGap
            | Self::Translation
            | Self::Goodwill
            | Self::NegativeGoodwill
            | Self::GoodwillDepreciation
            | Self::EquityMethod
            | Self::ConsolidatedReserves
            | Self::Minority => true,
            Self::Unclassified
            | Self::ResultGap
            | Self::GoodwillAmortization
            | Self::EquityMethodResult
            | Self::MinorityResult => false,
        }
    }
}

/// BalanceSide of the statements of an intragroup pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum BalanceSide {
    Sheet,
    Result,
}

/// One line: a CGNC prefix (or a dedicated line), by entity.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Line {
    /// Same order as the entities of the request.
    pub entities: Vec<i64>,
    pub eliminations: i64,
}

impl Line {
    pub fn aggregate(&self) -> i64 {
        self.entities.iter().sum()
    }
    pub fn consolidated(&self) -> i64 {
        self.aggregate() + self.eliminations
    }
}

/// Reciprocity of one pair of entities on one side of the statements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PairCheck {
    pub side: BalanceSide,
    pub first: String,
    pub second: String,
    /// Balance of `first` with `second`, and the opposite one.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub first_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub second_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub eliminated: i64,
    /// `first_cents + second_cents`: zero when reciprocal.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gap: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Balance {
    /// (kind, code truncated to the depth) → line, sorted.
    pub lines: BTreeMap<(BalanceRowKind, String), Line>,
    /// Eliminations of each line by entity (same order as the entities):
    /// the entity whose balance is cleared, or whose side is left on the
    /// gap line. Σ = `Line.eliminations`.
    pub eliminations_by_entity: BTreeMap<(BalanceRowKind, String), Vec<i64>>,
    pub pairs: Vec<PairCheck>,
}

/// BalanceSide of a CGNC code: classes 1 to 5 are the balance sheet.
pub fn side_of(code: &str) -> BalanceSide {
    match code.chars().next() {
        Some('1'..='5') => BalanceSide::Sheet,
        _ => BalanceSide::Result,
    }
}

/// Code shown at `depth` digits (1: class … 4: account).
fn truncate(code: &str, depth: usize) -> String {
    code.chars().take(depth.max(1)).collect()
}

/// Entries of the first entity with the second, and back (indexes).
type PairEntries = (Vec<usize>, Vec<usize>);

/// Splits `amount` over the entries at `idx`, by the size of their amounts.
fn spread(entries: &[Entry], idx: &[usize], amount: i64) -> Vec<(usize, i64)> {
    if amount == 0 || idx.is_empty() {
        return Vec::new();
    }
    let weights: Vec<Decimal> = idx
        .iter()
        .map(|i| Decimal::from(entries.get(*i).map_or(0, |e| e.cents).unsigned_abs()))
        .collect();
    match allocate_largest_remainder(Money::from_cents(amount), &weights) {
        Ok(parts) => idx.iter().copied().zip(parts.iter().map(|m| m.cents())).collect(),
        Err(_) => vec![(idx[0], amount)],
    }
}

/// Part of two opposite balances that offsets: the smaller one, with the
/// sign of `a`. Two balances of the same sense reconcile nothing.
fn reconciled(a: i64, b: i64) -> i64 {
    if a.signum() == b.signum() || a == 0 || b == 0 {
        return 0;
    }
    a.signum() * a.abs().min(b.abs())
}

/// Builds the balance of `entities` at `depth` digits.
pub fn consolidate(entities: &[String], entries: &[Entry], depth: usize) -> Balance {
    let col = |e: &str| entities.iter().position(|x| x == e);
    let width = entities.len();
    let mut out = Balance::default();
    let key = |e: &Entry| {
        if e.code.is_empty() {
            (BalanceRowKind::Unclassified, String::new())
        } else {
            (BalanceRowKind::Account, truncate(&e.code, depth))
        }
    };
    for e in entries {
        let Some(c) = col(&e.entity) else { continue };
        let line = out.lines.entry(key(e)).or_insert_with(|| Line {
            entities: vec![0; width],
            eliminations: 0,
        });
        line.entities[c] += e.cents;
    }
    // (side, first, second) → entries of first with second, and back.
    let mut pairs: BTreeMap<(BalanceSide, usize, usize), PairEntries> = BTreeMap::new();
    for (i, e) in entries.iter().enumerate() {
        let (Some(c), Some(p)) = (col(&e.entity), e.partner.as_deref().and_then(col)) else {
            continue;
        };
        if c == p || e.code.is_empty() {
            continue;
        }
        let side = side_of(&e.code);
        if c < p {
            pairs.entry((side, c, p)).or_default().0.push(i);
        } else {
            pairs.entry((side, p, c)).or_default().1.push(i);
        }
    }
    let mut moves: Vec<((BalanceRowKind, String), usize, i64)> = Vec::new();
    for ((side, first, second), (a_idx, b_idx)) in pairs {
        let a: i64 = a_idx.iter().map(|i| entries[*i].cents).sum();
        let b: i64 = b_idx.iter().map(|i| entries[*i].cents).sum();
        let m_a = reconciled(a, b);
        let m_b = -m_a;
        let gap_kind = match side {
            BalanceSide::Sheet => BalanceRowKind::SheetGap,
            BalanceSide::Result => BalanceRowKind::ResultGap,
        };
        // The reconciled part leaves both sides; the rest moves to the gap.
        for (idx, total, m, col) in [(&a_idx, a, m_a, first), (&b_idx, b, m_b, second)] {
            for (i, part) in spread(entries, idx, total) {
                moves.push((key(&entries[i]), col, -part));
            }
            moves.push(((gap_kind, String::new()), col, total - m));
        }
        out.pairs.push(PairCheck {
            side,
            first: entities[first].clone(),
            second: entities[second].clone(),
            first_cents: a,
            second_cents: b,
            eliminated: m_a.abs(),
            gap: a + b,
        });
    }
    for (k, col, cents) in moves {
        if cents == 0 && k.0 != BalanceRowKind::Account {
            continue;
        }
        out.eliminations_by_entity
            .entry(k.clone())
            .or_insert_with(|| vec![0; width])[col] += cents;
        out.lines
            .entry(k)
            .or_insert_with(|| Line {
                entities: vec![0; width],
                eliminations: 0,
            })
            .eliminations += cents;
    }
    out
}

/// Adds the translation difference of each entity (dedicated line).
pub fn add_translation(balance: &mut Balance, entities: &[String], by_entity: &BTreeMap<String, i64>) {
    let width = entities.len();
    for (e, cents) in by_entity {
        let (Some(c), true) = (entities.iter().position(|x| x == e), *cents != 0) else {
            continue;
        };
        balance
            .lines
            .entry((BalanceRowKind::Translation, String::new()))
            .or_insert_with(|| Line {
                entities: vec![0; width],
                eliminations: 0,
            })
            .entities[c] += cents;
    }
}

#[cfg(test)]
mod tests;
