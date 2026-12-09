//! Customer accounts (v1.8.0): aged balance of the receivables of an
//! entity at a date, from its customer ledger (invoices, credit notes and
//! payments) or from an aged balance computed elsewhere.
//!
//! Owner's decisions (09/12/2026): both imports are offered; the page
//! shows the aged balance, the top debtors and the DSO; customers are
//! identified by a code, their names only shown to the roles that see the
//! salaries.
//!
//! Rules taken by default (to be confirmed by the owner):
//! - a document without a due date is due on its date;
//! - the age is counted from the due date: not due, 1–30, 31–60, 61–90,
//!   91–180, 181–360 and over 360 days past due;
//! - within a matching code (lettrage), credits settle the debits of the
//!   same code first; what is left of a customer's credits settles its
//!   oldest debits (by due date), and what remains is an unapplied credit;
//! - the DSO of the invoices is the outstanding amount over the invoices
//!   of the last 365 days, times 365 (tenths of a day).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::assets;
use crate::treasury::delay;

pub mod follow;

/// First bucket overdue by more than 90 days (91 to 180 days).
pub const OVER_90: usize = 4;
/// Number of aging buckets.
pub const BUCKETS: usize = 7;
/// Codes of the buckets, in order (i18n `receivables.buckets.*`).
pub const BUCKET_CODES: [&str; BUCKETS] = ["NOT_DUE", "D30", "D60", "D90", "D180", "D360", "OVER360"];
/// Upper bound (days past due) of each bucket but the last.
const BOUNDS: [i64; BUCKETS - 1] = [0, 30, 60, 90, 180, 360];
/// Days of sales the DSO of the invoices is computed over.
pub const DSO_DAYS: i64 = 365;

/// One line of a customer ledger: an invoice (debit, positive amount), a
/// credit note or a payment (credit, negative amount).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LedgerEntry {
    pub customer: String,
    /// Document number.
    pub piece: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// `YYYY-MM-DD`; `None`: due on its date.
    pub due: Option<String>,
    /// Debit − credit, in cents.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub amount: i64,
    /// Matching code (lettrage), if any.
    pub letter: Option<String>,
    /// Row of the imported file (traceability).
    pub row: u32,
}

/// The ledger of one entity, as last imported.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ledger {
    pub entity: String,
    /// Import batch it comes from.
    pub batch: i64,
    /// Customer code → name (never sent to the roles without the right).
    pub names: BTreeMap<String, String>,
    pub entries: Vec<LedgerEntry>,
}

/// One customer of an aged balance.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AgedLine {
    pub customer: String,
    /// Outstanding amount per bucket (cents).
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub buckets: [i64; BUCKETS],
    /// Credits not set against any invoice (≤ 0).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub credit: i64,
}

impl AgedLine {
    pub fn total(&self) -> i64 {
        self.buckets.iter().sum::<i64>() + self.credit
    }
    /// Amount past due (every bucket but « not due »).
    pub fn overdue(&self) -> i64 {
        self.buckets.iter().skip(1).sum()
    }
    /// Debits overdue by more than 90 days.
    pub fn over_90(&self) -> i64 {
        self.buckets.iter().skip(OVER_90).sum()
    }
    pub fn add(&mut self, other: &AgedLine) {
        for (a, b) in self.buckets.iter_mut().zip(other.buckets) {
            *a += b;
        }
        self.credit += other.credit;
    }
}

/// An aged balance computed elsewhere, at one date.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgedSnapshot {
    pub entity: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    pub batch: i64,
    pub names: BTreeMap<String, String>,
    pub lines: Vec<AgedLine>,
}

/// Bucket of a document `days` past due (≤ 0: not due).
pub fn bucket(days: i64) -> usize {
    BOUNDS.iter().position(|b| days <= *b).unwrap_or(BUCKETS - 1)
}

/// What is left of a debit once credits are set against it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Open {
    due: i64,
    date: i64,
    piece: String,
    left: i64,
}

/// Sets `credit` (≤ 0) against the debits, oldest due first; returns
/// what is left of it.
fn settle(debits: &mut [Open], mut credit: i64) -> i64 {
    for d in debits.iter_mut() {
        if credit >= 0 {
            break;
        }
        let used = d.left.min(-credit);
        d.left -= used;
        credit += used;
    }
    credit
}

/// The aged balance of each customer of `entries` at day `at` (days
/// since 1970-01-01): the entries dated after it are ignored.
pub fn age(entries: &[LedgerEntry], at: i64) -> Vec<AgedLine> {
    // customer → letter ("" for none) → entries
    let mut by: BTreeMap<&str, BTreeMap<&str, Vec<&LedgerEntry>>> = BTreeMap::new();
    for e in entries {
        let Some(d) = assets::day(&e.date) else {
            continue;
        };
        if d > at {
            continue;
        }
        by.entry(&e.customer)
            .or_default()
            .entry(e.letter.as_deref().unwrap_or(""))
            .or_default()
            .push(e);
    }
    let open_of = |e: &LedgerEntry| -> Open {
        let date = assets::day(&e.date).unwrap_or(at);
        Open {
            due: e.due.as_deref().and_then(assets::day).unwrap_or(date),
            date,
            piece: e.piece.clone(),
            left: e.amount,
        }
    };
    let order =
        |v: &mut Vec<Open>| v.sort_by(|a, b| (a.due, a.date, &a.piece).cmp(&(b.due, b.date, &b.piece)));
    let mut out = Vec::new();
    for (customer, groups) in by {
        let mut pool: Vec<Open> = Vec::new();
        let mut credits = 0i64;
        for (letter, list) in groups {
            let mut debits: Vec<Open> = list.iter().filter(|e| e.amount > 0).map(|e| open_of(e)).collect();
            let credit: i64 = list.iter().filter(|e| e.amount < 0).map(|e| e.amount).sum();
            if letter.is_empty() {
                pool.extend(debits);
                credits += credit;
            } else {
                order(&mut debits);
                credits += settle(&mut debits, credit);
                pool.extend(debits.into_iter().filter(|d| d.left > 0));
            }
        }
        order(&mut pool);
        let credit = settle(&mut pool, credits);
        let mut line = AgedLine {
            customer: customer.to_owned(),
            credit,
            ..AgedLine::default()
        };
        for d in pool.iter().filter(|d| d.left > 0) {
            line.buckets[bucket(at - d.due)] += d.left;
        }
        if line.total() != 0 || line.buckets.iter().any(|b| *b != 0) {
            out.push(line);
        }
    }
    out
}

/// Invoices (positive entries) of each customer dated in the `DSO_DAYS`
/// days up to `at`.
pub fn sales(entries: &[LedgerEntry], at: i64) -> BTreeMap<String, i64> {
    let mut out: BTreeMap<String, i64> = BTreeMap::new();
    for e in entries.iter().filter(|e| e.amount > 0) {
        if let Some(d) = assets::day(&e.date) {
            if d <= at && d > at - DSO_DAYS {
                *out.entry(e.customer.clone()).or_default() += e.amount;
            }
        }
    }
    out
}

/// DSO of an outstanding amount over the invoices of `DSO_DAYS` days, in
/// tenths of a day; `None` without invoices or with a credit balance.
pub fn dso(outstanding: i64, invoiced: i64) -> Option<i64> {
    if outstanding < 0 {
        return None;
    }
    delay(outstanding, invoiced, DSO_DAYS)
}

/// Share of `part` in `whole`, in basis points (`None` if `whole` ≤ 0).
pub fn share_bps(part: i64, whole: i64) -> Option<i64> {
    (whole > 0).then(|| i64::try_from(i128::from(part) * 10_000 / i128::from(whole)).unwrap_or(0))
}

#[cfg(test)]
mod tests;
