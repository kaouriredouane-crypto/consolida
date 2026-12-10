//! IFRS restatements (v1.9.1): proposals computed from the CGNC books and
//! the registers of the project, each citing its standard and paragraphs,
//! then validated or rejected by a group role.
//!
//! - IFRS 16 leases: register of the contracts, or an estimate from the
//!   rents of account 6131 when an entity has no registered contract.
//! - IAS 19 retirement indemnities: projected unit credit method on the
//!   staff census, with a scale in hours of salary per year of seniority.
//! - IAS 38 start-up costs: the « non-valeurs » 211 and 212 are written off.
//! - IAS 12 deferred taxes on the temporary differences of the other
//!   restatements of the entity that are not rejected.
//!
//! Every proposal is a group of lines (debit positive) that sums to zero.
//! Business choices taken by default (to be confirmed by the owner,
//! recorded in docs/PLAN.md): rates are nominal annual rates compounded
//! monthly; the right-of-use asset is the initial lease liability,
//! depreciated on a straight line over the term; the opening effect goes to
//! account 1161, remeasurements of IAS 19 to 1158, deferred taxes to 3458
//! (asset) and 4458 (liability) against 6701.

mod benefits;
pub mod impairment;
mod lease;
mod nonvalue;
mod tax;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::balance::Entry;

pub use benefits::{default_scale, validate_employee, Band, Employee, Hypotheses};
pub use lease::{figures, validate as validate_lease, Frequency, Lease, LeaseFigures};

/// Opening effect on the equity (retained earnings).
pub const OPENING: &str = "1161";
/// Remeasurements of the defined benefit obligation (other reserves).
pub const OCI: &str = "1158";

/// Standard of a restatement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Standard {
    #[serde(rename = "IFRS16")]
    Ifrs16,
    #[serde(rename = "IAS19")]
    Ias19,
    #[serde(rename = "IAS38")]
    Ias38,
    #[serde(rename = "IAS12")]
    Ias12,
    /// Impairment of the goodwill: a consolidation restatement, applied by
    /// the IFRS statements after the IFRS 3 step (never to the entities).
    #[serde(rename = "IAS36")]
    Ias36,
}

impl Standard {
    pub const ALL: [Standard; 5] = [Self::Ifrs16, Self::Ias19, Self::Ias38, Self::Ias12, Self::Ias36];

    /// Paragraphs cited by the proposal.
    pub fn paragraphs(self) -> &'static [&'static str] {
        match self {
            Self::Ifrs16 => &["IFRS 16 §22", "IFRS 16 §26", "IFRS 16 §31", "IFRS 16 §36"],
            Self::Ias19 => &["IAS 19 §57", "IAS 19 §67", "IAS 19 §83", "IAS 19 §120"],
            Self::Ias38 => &["IAS 38 §69", "IAS 38 §71"],
            Self::Ias12 => &["IAS 12 §15", "IAS 12 §24", "IAS 12 §47", "IAS 12 §61A"],
            Self::Ias36 => &[
                "IAS 36 §30",
                "IAS 36 §33",
                "IAS 36 §90",
                "IAS 36 §104",
                "IAS 36 §C4",
                "IAS 36 §124",
            ],
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Ifrs16 => "IFRS16",
            Self::Ias19 => "IAS19",
            Self::Ias38 => "IAS38",
            Self::Ias12 => "IAS12",
            Self::Ias36 => "IAS36",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|x| x.code() == s)
    }
}

/// What a proposal is computed from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Basis {
    /// The register of the lease contracts.
    Register,
    /// An estimate from the rents of account 6131.
    Estimate,
    /// The staff census.
    Census,
    /// The balances of the entity.
    Balances,
    /// The other restatements of the entity.
    Restatements,
    /// Cash flow forecasts entered by the group (IAS 36).
    Forecast,
}

/// One line of a restatement (debit positive).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RLine {
    pub code: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
}

/// One figure shown with a proposal (key of `ifrs.details.*`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Detail {
    pub key: String,
    /// Contract or employee code the figure belongs to, if any.
    pub item: Option<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
}

/// A restatement proposed for one entity and one standard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Proposal {
    pub entity: String,
    pub standard: Standard,
    pub basis: Basis,
    pub paragraphs: Vec<String>,
    pub lines: Vec<RLine>,
    /// Effect on the opening equity (positive: increase).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub equity_opening: i64,
    /// Effect on the result of the period (positive: increase).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub result: i64,
    /// Effect on the other comprehensive income (positive: increase).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub oci: i64,
    pub details: Vec<Detail>,
    /// Digest of the lines: a decision is kept while it is unchanged.
    pub fingerprint: String,
}

/// Settings of the restatements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Settings {
    /// Group income tax rate (basis points).
    pub tax_rate_bps: u32,
    /// Rates of the entities that differ from the group rate.
    pub entity_tax_bps: BTreeMap<String, u32>,
    /// Term (months) and rate of the leases estimated from 6131.
    pub estimate_months: u32,
    pub estimate_rate_bps: u32,
    /// Hypotheses of IAS 19 for the group, and per entity when they differ.
    pub hypotheses: Hypotheses,
    pub entity_hypotheses: BTreeMap<String, Hypotheses>,
    /// IAS 36 hypotheses entered per subsidiary (otherwise prefilled).
    #[serde(default)]
    pub impairment: BTreeMap<String, impairment::Dcf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            tax_rate_bps: 2_000,
            entity_tax_bps: BTreeMap::new(),
            estimate_months: 60,
            estimate_rate_bps: 600,
            hypotheses: Hypotheses::default(),
            entity_hypotheses: BTreeMap::new(),
            impairment: BTreeMap::new(),
        }
    }
}

impl Settings {
    pub fn tax_of(&self, entity: &str) -> u32 {
        self.entity_tax_bps
            .get(entity)
            .copied()
            .unwrap_or(self.tax_rate_bps)
    }
    pub fn hypotheses_of(&self, entity: &str) -> &Hypotheses {
        self.entity_hypotheses.get(entity).unwrap_or(&self.hypotheses)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IfrsError {
    #[error("invalid date {0}")]
    Date(String),
    #[error("invalid lease {0}")]
    Lease(String),
    #[error("invalid employee {0}")]
    Employee(String),
    #[error("invalid hypotheses")]
    Hypotheses,
    #[error("invalid rate")]
    Rate,
    #[error("duplicate {0}")]
    Duplicate(String),
    #[error("unknown entity {0}")]
    UnknownEntity(String),
    #[error("invalid impairment hypotheses")]
    Impairment,
}

impl IfrsError {
    pub fn key(&self) -> &'static str {
        match self {
            Self::Date(_) => "ifrs.errors.date",
            Self::Lease(_) => "ifrs.errors.lease",
            Self::Employee(_) => "ifrs.errors.employee",
            Self::Hypotheses => "ifrs.errors.hypotheses",
            Self::Rate => "ifrs.errors.rate",
            Self::Duplicate(_) => "ifrs.errors.duplicate",
            Self::UnknownEntity(_) => "ifrs.errors.unknownEntity",
            Self::Impairment => "ifrs.errors.impairment",
        }
    }
}

/// Validation of the settings (rates up to 100 %, a term, a scale).
pub fn validate_settings(s: &Settings) -> Result<(), IfrsError> {
    let rates = [s.tax_rate_bps, s.estimate_rate_bps]
        .into_iter()
        .chain(s.entity_tax_bps.values().copied());
    if rates.into_iter().any(|r| r > 10_000) || s.estimate_months == 0 || s.estimate_months > 600 {
        return Err(IfrsError::Rate);
    }
    s.impairment.values().try_for_each(impairment::validate)?;
    std::iter::once(&s.hypotheses)
        .chain(s.entity_hypotheses.values())
        .try_for_each(benefits::validate)
}

/// Input of the proposals of one closing month.
pub struct Input<'a> {
    pub entities: &'a [String],
    /// First month of the fiscal year (AAAA-MM) and closing month.
    pub fiscal_start: &'a str,
    pub closing: &'a str,
    /// Positions at the closing and result of the year to date (debit +).
    pub closing_entries: &'a [Entry],
    /// Positions at the end of the previous fiscal year, when known.
    pub opening_entries: Option<&'a [Entry]>,
    pub leases: &'a [Lease],
    pub employees: &'a [Employee],
    pub settings: &'a Settings,
    /// Restatements rejected: left out of the deferred taxes.
    pub rejected: &'a BTreeSet<(String, Standard)>,
}

/// The proposals of every entity, in entity then standard order.
pub fn propose(input: &Input) -> Result<Vec<Proposal>, IfrsError> {
    let start = month(input.fiscal_start)?;
    let close = month(input.closing)?;
    let mut out = Vec::new();
    for entity in input.entities {
        let books = Books::of(input.closing_entries, entity);
        let opening = input.opening_entries.map(|e| Books::of(e, entity));
        let mut mine = Vec::new();
        let leases: Vec<&Lease> = input.leases.iter().filter(|l| &l.entity == entity).collect();
        if let Some(p) = lease::propose(entity, &leases, &books, start, close, input.settings)? {
            mine.push(p);
        }
        let staff: Vec<&Employee> = input.employees.iter().filter(|e| &e.entity == entity).collect();
        let hyp = input.settings.hypotheses_of(entity);
        if let Some(p) = benefits::propose(entity, &staff, hyp, &books, opening.as_ref(), start, close)? {
            mine.push(p);
        }
        if let Some(p) = nonvalue::propose(entity, &books, opening.as_ref()) {
            mine.push(p);
        }
        let kept: Vec<&Proposal> = mine
            .iter()
            .filter(|p| !input.rejected.contains(&(entity.clone(), p.standard)))
            .collect();
        if let Some(p) = tax::propose(entity, &kept, input.settings.tax_of(entity)) {
            mine.push(p);
        }
        out.extend(mine);
    }
    Ok(out)
}

/// Balances of one entity by account code (debit +).
#[derive(Debug, Default, Clone)]
pub(crate) struct Books {
    by_code: BTreeMap<String, i64>,
}

impl Books {
    fn of(entries: &[Entry], entity: &str) -> Self {
        let mut by_code = BTreeMap::new();
        for e in entries
            .iter()
            .filter(|e| e.entity == entity && !e.code.is_empty())
        {
            *by_code.entry(e.code.clone()).or_insert(0) += e.cents;
        }
        Self { by_code }
    }
    /// Sum of the accounts starting with `prefix`.
    pub(crate) fn sum(&self, prefix: &str) -> i64 {
        self.by_code
            .iter()
            .filter(|(c, _)| c.starts_with(prefix))
            .map(|(_, v)| v)
            .sum()
    }
    /// Accounts starting with `prefix`, with their balance.
    pub(crate) fn accounts(&self, prefix: &str) -> Vec<(String, i64)> {
        self.by_code
            .iter()
            .filter(|(c, v)| c.starts_with(prefix) && **v != 0)
            .map(|(c, v)| (c.clone(), *v))
            .collect()
    }
}

/// `(year, month)` of `AAAA-MM` or `AAAA-MM-JJ`.
pub(crate) fn month(s: &str) -> Result<(i32, u32), IfrsError> {
    let bad = || IfrsError::Date(s.to_owned());
    let y: i32 = s.get(0..4).and_then(|x| x.parse().ok()).ok_or_else(bad)?;
    let m: u32 = s.get(5..7).and_then(|x| x.parse().ok()).ok_or_else(bad)?;
    if s.get(4..5) != Some("-") || !(1..=12).contains(&m) {
        return Err(bad());
    }
    Ok((y, m))
}

/// Months from `a` to `b` (b − a).
pub(crate) fn months_between(a: (i32, u32), b: (i32, u32)) -> i64 {
    i64::from(b.0 - a.0) * 12 + i64::from(b.1) - i64::from(a.1)
}

/// Whether `s` is a valid calendar date `AAAA-MM-JJ`.
pub(crate) fn valid_date(s: &str) -> bool {
    let Ok((y, m)) = month(s) else {
        return false;
    };
    let Some(d) = s.get(8..10).and_then(|x| x.parse::<u32>().ok()) else {
        return false;
    };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let max = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    s.len() == 10 && s.get(7..8) == Some("-") && (1..=max).contains(&d)
}

/// `base^n` (square and multiply).
pub(crate) fn pow(base: Decimal, mut n: u32) -> Decimal {
    let (mut acc, mut b) = (Decimal::ONE, base);
    while n > 0 {
        if n & 1 == 1 {
            acc *= b;
        }
        b *= b;
        n >>= 1;
    }
    acc
}

/// Basis points as a fraction.
pub(crate) fn bps(v: u32) -> Decimal {
    Decimal::new(i64::from(v), 4)
}

/// Cents rounded half away from zero.
pub(crate) fn part(d: Decimal) -> i64 {
    use rust_decimal::prelude::ToPrimitive;
    d.round_dp_with_strategy(0, rust_decimal::RoundingStrategy::MidpointAwayFromZero)
        .to_i64()
        .unwrap_or(0)
}

/// A proposal from its lines: merged by account, zero lines dropped,
/// effects and digest derived. `None` when every line is zero.
pub(crate) fn proposal(
    entity: &str,
    standard: Standard,
    basis: Basis,
    lines: Vec<(&str, i64)>,
    details: Vec<Detail>,
) -> Option<Proposal> {
    let mut merged: BTreeMap<String, i64> = BTreeMap::new();
    for (code, cents) in lines {
        *merged.entry(code.to_owned()).or_insert(0) += cents;
    }
    let lines: Vec<RLine> = merged
        .into_iter()
        .filter(|(_, c)| *c != 0)
        .map(|(code, cents)| RLine { code, cents })
        .collect();
    if lines.is_empty() {
        return None;
    }
    let of = |pred: &dyn Fn(&str) -> bool| -> i64 {
        lines.iter().filter(|l| pred(&l.code)).map(|l| l.cents).sum()
    };
    let result = -of(&|c| c.starts_with('6') || c.starts_with('7'));
    let equity_opening = -of(&|c| c == OPENING);
    let oci = -of(&|c| c == OCI);
    let fingerprint = digest(&lines);
    Some(Proposal {
        entity: entity.to_owned(),
        standard,
        basis,
        paragraphs: standard.paragraphs().iter().map(|p| (*p).to_owned()).collect(),
        lines,
        equity_opening,
        result,
        oci,
        details,
        fingerprint,
    })
}

/// FNV-1a digest of the lines.
fn digest(lines: &[RLine]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for l in lines {
        for b in l.code.bytes().chain(l.cents.to_le_bytes()) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{h:016x}")
}

pub(crate) fn detail(key: &str, item: Option<&str>, cents: i64) -> Detail {
    Detail {
        key: key.to_owned(),
        item: item.map(str::to_owned),
        cents,
    }
}
