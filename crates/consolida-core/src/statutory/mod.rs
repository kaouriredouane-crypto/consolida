//! Statutory consolidation (v1.9.0, CGNC): the register of the holding
//! links, the perimeter (percentages of interest and control, method of
//! each entity) and the consolidation entries that turn the aggregated
//! trial balance into the consolidated one.
//!
//! Methods: full integration (exclusive control, `FULL`), proportional
//! integration (joint control, `PROPORTIONAL`), equity method (significant
//! influence, `EQUITY`). Every consolidation entry belongs to a group of
//! lines that sums to zero (one group per subsidiary and per dividend), so
//! that the consolidated balance stays balanced (CLAUDE.md §6.3).
//!
//! Business choices taken by default (to be confirmed by the owner,
//! recorded in docs/PLAN.md): goodwill is the group share
//! `interest(holder) × (cost − held % × equity at acquisition)`; the
//! minority interests are `(1 − interest)` of the equity of the
//! subsidiary, and they bear the same share of its translation
//! difference (owner's review of 11/12/2026); of the year of an acquisition, only the result earned
//! from the month of the acquisition is integrated (the earlier months
//! join the acquired net assets, owner's review of 11/12/2026); no
//! fair-value adjustment; the eliminated shares are posted
//! on account 2510.

mod journal;
mod perimeter;
mod scale;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::balance::{self, Balance, BalanceRowKind, Entry};

pub use journal::{ifrs_goodwill, net_assets};
pub use perimeter::{perimeter, Perimeter};

/// One holding link of the register.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Link {
    pub holder: String,
    pub subsidiary: String,
    /// Direct percentage of interest held, in basis points (1..=10 000).
    pub interest_bps: u32,
    /// Percentage of the voting rights, in basis points (0..=10 000).
    pub control_bps: u32,
    /// Control shared with partners outside the group (joint control).
    pub joint: bool,
    /// Date of acquisition, YYYY-MM-DD.
    pub acquired: String,
    /// Cost of the shares in the books of the holder.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_cents: i64,
    /// Equity of the subsidiary at the acquisition (100 %, a credit
    /// counted positive).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub equity_cents: i64,
    /// Amortization period of the goodwill in years (0: not amortized).
    pub goodwill_years: u32,
}

/// Consolidation method of an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Method {
    /// Head of the group (held by no other entity).
    Parent,
    Full,
    Proportional,
    Equity,
    Excluded,
}

/// Why an entity is out of the perimeter, or how it entered it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum PerimeterNote {
    /// All its links were acquired after the closing.
    AcquiredLater,
    /// Control below 20 %.
    NoInfluence,
    /// Acquired during the fiscal year: only its result earned from the
    /// month of the acquisition is integrated.
    AcquiredInYear,
    /// Neither held nor holding in a non-empty register.
    NotHeld,
}

/// One entity of the perimeter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PerimeterRow {
    pub entity: String,
    pub method: Method,
    /// Percentage of interest of the group, in basis points (rounded).
    pub interest_bps: u32,
    /// Percentage of control of the group, in basis points.
    pub control_bps: u32,
    /// Integration rate (100 % full, interest proportional, 0 otherwise).
    pub factor_bps: u32,
    /// Direct holders (links active at the closing).
    pub holders: Vec<String>,
    pub note: Option<PerimeterNote>,
}

/// Step of the consolidation a journal line belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum JournalStep {
    /// Elimination of the shares against the equity of the subsidiary.
    Shares,
    /// Result earned before an acquisition of the year, taken out of the
    /// consolidated result.
    PreAcquisition,
    /// Minority share of the result.
    MinorityResult,
    /// Minority share of the translation difference.
    Translation,
    /// Amortization of the goodwill.
    Amortization,
    /// Valuation of an entity accounted for by the equity method.
    EquityMethod,
    /// Elimination of an intragroup dividend.
    Dividends,
}

/// One line of the consolidation journal (debit − credit).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct JournalLine {
    pub subsidiary: String,
    pub holder: Option<String>,
    pub step: JournalStep,
    pub kind: BalanceRowKind,
    /// CGNC account of an `ACCOUNT` line; empty otherwise.
    pub code: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
}

/// Cost of the shares of a holder: register against its 251 accounts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SharesCheck {
    pub holder: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub register_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ledger_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gap_cents: i64,
}

/// Invalid register.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StatutoryError {
    #[error("an entity cannot hold itself: {0}")]
    SelfHolding(String),
    #[error("unknown entity {0}")]
    UnknownEntity(String),
    #[error("duplicate link {0} → {1}")]
    Duplicate(String, String),
    #[error("percentage out of range")]
    Percentage,
    #[error("more than 100 % of {0} is held")]
    OverHeld(String),
    #[error("circular holding through {0}")]
    Cycle(String),
    #[error("invalid date {0}")]
    Date(String),
    #[error("negative cost")]
    Cost,
    #[error("amortization period out of range")]
    Years,
}

impl StatutoryError {
    /// i18n key (under `statutory.errors`).
    pub fn key(&self) -> &'static str {
        match self {
            Self::SelfHolding(_) => "statutory.errors.selfHolding",
            Self::UnknownEntity(_) => "statutory.errors.unknownEntity",
            Self::Duplicate(..) => "statutory.errors.duplicate",
            Self::Percentage => "statutory.errors.percentage",
            Self::OverHeld(_) => "statutory.errors.overHeld",
            Self::Cycle(_) => "statutory.errors.cycle",
            Self::Date(_) => "statutory.errors.date",
            Self::Cost => "statutory.errors.cost",
            Self::Years => "statutory.errors.years",
        }
    }
}

/// Year and month of a YYYY-MM or YYYY-MM-DD date.
fn year_month(s: &str) -> Option<(i32, u32)> {
    let y: i32 = s.get(0..4)?.parse().ok()?;
    let m: u32 = s.get(5..7)?.parse().ok()?;
    if s.get(4..5) != Some("-") || !(1..=12).contains(&m) {
        return None;
    }
    Some((y, m))
}

fn valid_date(s: &str) -> bool {
    let Some((_, m)) = year_month(s) else {
        return false;
    };
    let Some(d) = s.get(8..10).and_then(|d| d.parse::<u32>().ok()) else {
        return false;
    };
    let max = match m {
        2 => 29,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    s.len() == 10 && s.get(7..8) == Some("-") && (1..=max).contains(&d)
}

/// Checks the register against the entities of the project.
pub fn validate(entities: &[String], links: &[Link]) -> Result<(), StatutoryError> {
    let mut held: BTreeMap<&str, u32> = BTreeMap::new();
    let mut seen = std::collections::BTreeSet::new();
    for l in links {
        for e in [&l.holder, &l.subsidiary] {
            if !entities.contains(e) {
                return Err(StatutoryError::UnknownEntity(e.clone()));
            }
        }
        if l.holder == l.subsidiary {
            return Err(StatutoryError::SelfHolding(l.holder.clone()));
        }
        if !seen.insert((l.holder.as_str(), l.subsidiary.as_str())) {
            return Err(StatutoryError::Duplicate(l.holder.clone(), l.subsidiary.clone()));
        }
        if !(1..=10_000).contains(&l.interest_bps) || l.control_bps > 10_000 {
            return Err(StatutoryError::Percentage);
        }
        if !valid_date(&l.acquired) {
            return Err(StatutoryError::Date(l.acquired.clone()));
        }
        if l.cost_cents < 0 {
            return Err(StatutoryError::Cost);
        }
        if l.goodwill_years > 40 {
            return Err(StatutoryError::Years);
        }
        let sum = held.entry(l.subsidiary.as_str()).or_default();
        *sum += l.interest_bps;
        if *sum > 10_000 {
            return Err(StatutoryError::OverHeld(l.subsidiary.clone()));
        }
    }
    perimeter::order(entities, links).map(|_| ())
}

/// Data of one statutory consolidation, at the closing of `closing`.
pub struct Input<'a> {
    pub entities: &'a [String],
    /// Converted balances of all the entities of the scope.
    pub entries: &'a [Entry],
    /// Translation difference by entity.
    pub translation: &'a BTreeMap<String, i64>,
    /// Result lines (converted, unscaled) of the months before the
    /// acquisition of the subsidiaries acquired during the fiscal year.
    pub pre_acquisition: &'a [Entry],
    pub links: &'a [Link],
    /// Month of the closing, YYYY-MM.
    pub closing: &'a str,
    /// First month of the fiscal year, YYYY-MM.
    pub fiscal_start: &'a str,
}

/// Result of a statutory consolidation.
#[derive(Debug, Clone)]
pub struct Outcome {
    pub perimeter: Vec<PerimeterRow>,
    /// Integrated entities: the columns of `balance`.
    pub columns: Vec<String>,
    /// Integrated balance; the eliminations include the consolidation
    /// journal.
    pub balance: Balance,
    pub journal: Vec<JournalLine>,
    pub shares: Vec<SharesCheck>,
}

/// Runs the statutory consolidation.
pub fn consolidate(input: &Input) -> Result<Outcome, StatutoryError> {
    let per = perimeter(input.entities, input.links, input.closing, input.fiscal_start)?;
    let factors = perimeter::factors(&per);
    let columns: Vec<String> = per
        .rows
        .iter()
        .filter(|r| r.factor_bps > 0)
        .map(|r| r.entity.clone())
        .collect();
    let integrated = scale::integrate(input.entries, &factors);
    let mut b = balance::consolidate(&columns, &integrated.entries, 4);
    let translation: BTreeMap<String, i64> = input
        .translation
        .iter()
        .filter_map(|(e, c)| {
            let f = factors.get(e).copied().unwrap_or_default();
            (!f.is_zero()).then(|| (e.clone(), scale::part(f * rust_decimal::Decimal::from(*c))))
        })
        .collect();
    balance::add_translation(&mut b, &columns, &translation);
    let journal = journal::build(&journal::Context {
        perimeter: &per,
        factors: &factors,
        raw: input.entries,
        integrated: &integrated.entries,
        dividends: &integrated.dividends,
        pre_acquisition: input.pre_acquisition,
        translation: &translation,
        closing: input.closing,
        fiscal_start: input.fiscal_start,
    });
    for l in &journal {
        let col = columns.iter().position(|c| c == &l.subsidiary).or_else(|| {
            l.holder
                .as_ref()
                .and_then(|h| columns.iter().position(|c| c == h))
        });
        post(&mut b, columns.len(), col, l);
    }
    let shares = shares_checks(input, &per);
    Ok(Outcome {
        perimeter: per.rows,
        columns,
        balance: b,
        journal,
        shares,
    })
}

fn post(b: &mut Balance, width: usize, col: Option<usize>, l: &JournalLine) {
    let key = (l.kind, l.code.clone());
    if let Some(c) = col {
        b.eliminations_by_entity
            .entry(key.clone())
            .or_insert_with(|| vec![0; width])[c] += l.cents;
    }
    b.lines
        .entry(key)
        .or_insert_with(|| balance::Line {
            entities: vec![0; width],
            eliminations: 0,
        })
        .eliminations += l.cents;
}

/// Register cost of the active links of each holder against its 251
/// accounts (unscaled).
fn shares_checks(input: &Input, per: &perimeter::Perimeter) -> Vec<SharesCheck> {
    let mut register: BTreeMap<&str, i64> = BTreeMap::new();
    for l in per.active.iter().filter_map(|i| input.links.get(*i)) {
        *register.entry(l.holder.as_str()).or_default() += l.cost_cents;
    }
    register
        .into_iter()
        .map(|(h, reg)| {
            let ledger: i64 = input
                .entries
                .iter()
                .filter(|e| e.entity == h && e.code.starts_with("251"))
                .map(|e| e.cents)
                .sum();
            SharesCheck {
                holder: h.to_owned(),
                register_cents: reg,
                ledger_cents: ledger,
                gap_cents: ledger - reg,
            }
        })
        .collect()
}
