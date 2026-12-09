//! Doubtful receivables and collection follow-up (v1.8.1).
//!
//! Owner's decisions (09/12/2026):
//! - the proposed provision applies a rate per aging bucket (a grid the
//!   group administrator or controller may change), then the exceptions
//!   set for a customer: a forced rate (dispute, bankruptcy) or an
//!   exclusion (public customer, guarantee);
//! - the base is the amount excluding VAT, at the entity's VAT rate;
//! - the proposal is compared with the provisions in the balance (3942):
//!   the difference is an additional allowance (6196) or a reversal
//!   (7196), shown and never booked;
//! - the follow-up proposes a level from the oldest overdue amount
//!   (friendly reminder after 30 days, second reminder after 60, formal
//!   notice after 90) and keeps the last reminder sent and a comment.
//!
//! Rules taken by default (to be confirmed by the owner):
//! - only the open debits are provisioned; an unapplied credit of the
//!   customer does not reduce the base;
//! - a forced rate applies to all the customer's open debits, due or not;
//! - each bucket's amount is rounded to the cent (half away from zero),
//!   and the excluding-VAT base is split over the buckets by the largest
//!   remainder, so that the buckets add up to the base exactly.

use serde::{Deserialize, Serialize};

use super::BUCKETS;

/// Rates of the default grid, basis points: nothing up to 90 days past
/// due, 25 % from 91 to 180 days, 50 % from 181 to 360, 100 % beyond.
pub const DEFAULT_GRID: [u32; BUCKETS] = [0, 0, 0, 0, 2_500, 5_000, 10_000];
/// 100 %, basis points.
pub const FULL: u32 = 10_000;

/// Exception set for one customer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE", tag = "kind", content = "rateBps")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ProvisionRule {
    /// Not provisioned (public customer, guarantee…).
    Exclude,
    /// This rate on all its open debits, basis points.
    Rate(u32),
}

/// Reminder levels, from the mildest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum DunningLevel {
    /// Friendly reminder, from 31 days past due.
    First,
    /// Second reminder, from 61 days.
    Second,
    /// Formal notice, from 91 days.
    Notice,
}

/// Whether a grid is valid: every rate from 0 to 100 %, never lower than
/// the rate of a younger bucket.
pub fn valid_grid(grid: &[u32; BUCKETS]) -> bool {
    grid.iter().all(|r| *r <= FULL) && grid.windows(2).all(|w| w[0] <= w[1])
}

/// `amount × num / den`, rounded half away from zero (`den > 0`).
fn scale(amount: i64, num: i64, den: i64) -> i64 {
    let p = i128::from(amount) * i128::from(num);
    let d = i128::from(den);
    let q = (p.abs() + d / 2) / d;
    i64::try_from(if p < 0 { -q } else { q }).unwrap_or(i64::MAX)
}

/// Amount excluding VAT of an amount including it, at `vat_bps`.
pub fn excl_vat(incl: i64, vat_bps: i64) -> i64 {
    scale(incl, 10_000, 10_000 + vat_bps.max(0))
}

/// Excluding-VAT base of each bucket of open debits: the base of their
/// total, split by the largest remainder (Σ buckets = base).
pub fn bases(debits: &[i64; BUCKETS], vat_bps: i64) -> [i64; BUCKETS] {
    let total: i64 = debits.iter().sum();
    let base = excl_vat(total, vat_bps);
    let mut out = [0i64; BUCKETS];
    if total <= 0 {
        return out;
    }
    let mut rest: Vec<(usize, i128)> = Vec::with_capacity(BUCKETS);
    for (i, d) in debits.iter().enumerate() {
        let p = i128::from(*d) * i128::from(base);
        let t = i128::from(total);
        out[i] = i64::try_from(p / t).unwrap_or(0);
        rest.push((i, p % t));
    }
    let mut left = base - out.iter().sum::<i64>();
    rest.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (i, _) in rest {
        if left <= 0 {
            break;
        }
        out[i] += 1;
        left -= 1;
    }
    out
}

/// Proposed provision of a customer, and its excluding-VAT base.
pub fn provision(
    debits: &[i64; BUCKETS],
    grid: &[u32; BUCKETS],
    rule: Option<ProvisionRule>,
    vat_bps: i64,
) -> (i64, i64) {
    let b = bases(debits, vat_bps);
    let base: i64 = b.iter().sum();
    let proposed = match rule {
        Some(ProvisionRule::Exclude) => 0,
        Some(ProvisionRule::Rate(r)) => scale(base, i64::from(r.min(FULL)), i64::from(FULL)),
        None => b
            .iter()
            .zip(grid)
            .map(|(a, r)| scale(*a, i64::from(*r), i64::from(FULL)))
            .sum(),
    };
    (base, proposed)
}

/// Reminder level proposed from the oldest overdue debit.
pub fn dunning_level(debits: &[i64; BUCKETS]) -> Option<DunningLevel> {
    let oldest = (0..BUCKETS).rev().find(|i| debits[*i] > 0)?;
    match oldest {
        0 | 1 => None,
        2 => Some(DunningLevel::First),
        3 => Some(DunningLevel::Second),
        _ => Some(DunningLevel::Notice),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn the_default_grid_provisions_the_old_debits_excluding_vat() {
        // 120 000 incl. 20 % VAT, all over 360 days: 100 000 at 100 %.
        let d = [0, 0, 0, 0, 0, 0, 12_000_000];
        assert_eq!(
            provision(&d, &DEFAULT_GRID, None, 2_000),
            (10_000_000, 10_000_000)
        );
        // 60 000 at 91–180 days and 60 000 at 181–360: 25 % and 50 % of 50 000.
        let d = [0, 0, 0, 0, 6_000_000, 6_000_000, 0];
        assert_eq!(provision(&d, &DEFAULT_GRID, None, 2_000), (10_000_000, 3_750_000));
        // Nothing past 90 days: nothing proposed.
        let d = [5_000_000, 1_000_000, 0, 700_000, 0, 0, 0];
        assert_eq!(provision(&d, &DEFAULT_GRID, None, 2_000).1, 0);
    }

    #[test]
    fn a_customer_rule_overrides_the_grid() {
        let d = [1_200_000, 0, 0, 0, 0, 0, 0];
        assert_eq!(
            provision(&d, &DEFAULT_GRID, Some(ProvisionRule::Rate(5_000)), 2_000).1,
            500_000
        );
        let d = [0, 0, 0, 0, 0, 0, 1_200_000];
        assert_eq!(
            provision(&d, &DEFAULT_GRID, Some(ProvisionRule::Exclude), 2_000).1,
            0
        );
        // Zero VAT: the base is the balance.
        assert_eq!(provision(&d, &DEFAULT_GRID, None, 0), (1_200_000, 1_200_000));
    }

    #[test]
    fn grids_and_levels() {
        assert!(valid_grid(&DEFAULT_GRID));
        assert!(!valid_grid(&[0, 0, 0, 5_000, 2_500, 5_000, 10_000]));
        assert!(!valid_grid(&[0, 0, 0, 0, 0, 0, 10_001]));
        assert_eq!(dunning_level(&[100, 100, 0, 0, 0, 0, 0]), None);
        assert_eq!(dunning_level(&[0, 0, 1, 0, 0, 0, 0]), Some(DunningLevel::First));
        assert_eq!(dunning_level(&[0, 5, 0, 1, 0, 0, 0]), Some(DunningLevel::Second));
        assert_eq!(dunning_level(&[0, 0, 0, 0, 0, 0, 1]), Some(DunningLevel::Notice));
        assert_eq!(excl_vat(-1_200, 2_000), -1_000);
    }

    proptest! {
        #[test]
        fn the_bases_add_up_to_the_base_and_never_exceed_the_debits(
            debits in prop::array::uniform7(0i64..50_000_000),
            vat in 0i64..3_000,
        ) {
            let b = bases(&debits, vat);
            let total: i64 = debits.iter().sum();
            prop_assert_eq!(b.iter().sum::<i64>(), excl_vat(total, vat));
            for (x, d) in b.iter().zip(debits) {
                prop_assert!(*x >= 0 && *x <= d);
            }
            let (base, proposed) = provision(&debits, &DEFAULT_GRID, None, vat);
            prop_assert!(proposed >= 0 && proposed <= base);
        }
    }
}
