//! Global budget of an entity (roadmap step 3): one line per account of
//! classes 6 and 7, entered as an annual amount spread over the months of
//! the fiscal year, or as twelve monthly amounts.
//!
//! Pure computations only: phasing of a line (equal parts, profile of a
//! reference, months as entered) and uplift of a reference by a percentage.
//! The sum of the months always equals the annual amount, to the cent
//! (largest remainder method, CLAUDE.md C5).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::money::{allocate_largest_remainder, split_evenly, Money};

/// How the annual amount of a line is spread over the months.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Phasing {
    /// Equal parts (the remainder cents go to the first months).
    Even,
    /// Monthly profile of the reference version on the same account.
    Profile,
    /// Twelve amounts entered one by one; the annual is their sum.
    Monthly,
}

/// A line of the global budget, as entered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BudgetLine {
    pub account: String,
    pub phasing: Phasing,
    /// Annual amount in cents (positive for a product as for a charge).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub annual: i64,
    /// Monthly amounts in cents: entered (`MONTHLY`), computed otherwise.
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub months: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum BudgetError {
    /// The number of months does not match the fiscal year.
    #[error("wrong number of months")]
    Months,
    /// The reference has no usable profile for this account (no amount,
    /// or a negative month).
    #[error("no usable profile")]
    Profile,
    #[error("arithmetic overflow")]
    Overflow,
}

impl BudgetError {
    /// i18n key of the error (under `globalBudget.errors`).
    pub fn key(self) -> &'static str {
        match self {
            BudgetError::Months => "globalBudget.errors.months",
            BudgetError::Profile => "globalBudget.errors.profile",
            BudgetError::Overflow => "globalBudget.errors.overflow",
        }
    }
}

/// Monthly amounts of a line over `count` months. `profile` is the
/// reference on the same account and months, used by `PROFILE` only.
pub fn phase(line: &BudgetLine, count: usize, profile: Option<&[i64]>) -> Result<Vec<i64>, BudgetError> {
    let cents = |parts: Vec<Money>| parts.into_iter().map(Money::cents).collect::<Vec<i64>>();
    match line.phasing {
        Phasing::Even => split_evenly(Money::from_cents(line.annual), count)
            .map(cents)
            .map_err(|_| BudgetError::Overflow),
        Phasing::Profile => {
            let profile = profile.ok_or(BudgetError::Profile)?;
            if profile.len() != count || profile.iter().any(|m| *m < 0) || profile.iter().all(|m| *m == 0) {
                return Err(BudgetError::Profile);
            }
            let weights: Vec<Decimal> = profile.iter().map(|m| Decimal::from(*m)).collect();
            allocate_largest_remainder(Money::from_cents(line.annual), &weights)
                .map(cents)
                .map_err(|_| BudgetError::Overflow)
        }
        Phasing::Monthly => {
            if line.months.len() != count {
                return Err(BudgetError::Months);
            }
            Ok(line.months.clone())
        }
    }
}

/// The line with its months computed and its annual equal to their sum.
pub fn normalize(
    line: &BudgetLine,
    count: usize,
    profile: Option<&[i64]>,
) -> Result<BudgetLine, BudgetError> {
    let months = phase(line, count, profile)?;
    let annual = months
        .iter()
        .try_fold(0i64, |acc, m| acc.checked_add(*m))
        .ok_or(BudgetError::Overflow)?;
    Ok(BudgetLine {
        account: line.account.clone(),
        phasing: line.phasing,
        annual,
        months,
    })
}

/// `base` raised by `bps` basis points (1 % = 100), rounded to the cent,
/// half away from zero.
pub fn uplift(base: i64, bps: i64) -> Result<i64, BudgetError> {
    let num = i128::from(base)
        .checked_mul(i128::from(bps) + 10_000)
        .ok_or(BudgetError::Overflow)?;
    let half = if num < 0 { -5_000 } else { 5_000 };
    i64::try_from((num + half) / 10_000).map_err(|_| BudgetError::Overflow)
}

/// A line to preview while it is being entered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PreviewItem {
    pub line: BudgetLine,
    /// Reference months on the same account (profile and uplift base).
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub reference: Vec<i64>,
    /// « Take the reference + x % »: basis points (1 % = 100).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub uplift_bps: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PreviewResult {
    /// The line with its months; `None` when it cannot be computed.
    pub line: Option<BudgetLine>,
    /// i18n key of the error.
    pub error: Option<String>,
}

fn usable(profile: &[i64]) -> bool {
    profile.iter().all(|m| *m >= 0) && profile.iter().any(|m| *m > 0)
}

/// Months of a line being entered. With an uplift, the annual becomes the
/// reference total raised by the percentage, spread on the profile of the
/// reference when it is usable, in equal parts otherwise.
pub fn preview(item: &PreviewItem) -> PreviewResult {
    let mut line = item.line.clone();
    if let Some(bps) = item.uplift_bps {
        let base = item.reference.iter().try_fold(0i64, |acc, m| acc.checked_add(*m));
        match base.ok_or(BudgetError::Overflow).and_then(|b| uplift(b, bps)) {
            Ok(annual) => line.annual = annual,
            Err(e) => {
                return PreviewResult {
                    line: None,
                    error: Some(e.key().into()),
                }
            }
        }
        if line.phasing == Phasing::Monthly || (line.phasing == Phasing::Profile && !usable(&item.reference))
        {
            line.phasing = if usable(&item.reference) {
                Phasing::Profile
            } else {
                Phasing::Even
            };
        }
    }
    match normalize(&line, 12, Some(&item.reference)) {
        Ok(l) => PreviewResult {
            line: Some(l),
            error: None,
        },
        Err(e) => PreviewResult {
            line: None,
            error: Some(e.key().into()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn line(phasing: Phasing, annual: i64, months: Vec<i64>) -> BudgetLine {
        BudgetLine {
            account: "6131".into(),
            phasing,
            annual,
            months,
        }
    }

    #[test]
    fn even_spreading_keeps_every_cent() {
        let m = phase(&line(Phasing::Even, 10_000_001, vec![]), 12, None).unwrap();
        assert_eq!(m.len(), 12);
        assert_eq!(m.iter().sum::<i64>(), 10_000_001);
        assert!(m.iter().max().unwrap() - m.iter().min().unwrap() <= 1);
    }

    #[test]
    fn profile_follows_the_reference_months() {
        let mut profile = vec![0; 12];
        profile[0] = 1;
        profile[6] = 3;
        let m = phase(&line(Phasing::Profile, 400, vec![]), 12, Some(&profile)).unwrap();
        assert_eq!((m[0], m[6], m.iter().sum::<i64>()), (100, 300, 400));
    }

    #[test]
    fn a_profile_needs_a_positive_reference() {
        let l = line(Phasing::Profile, 400, vec![]);
        assert_eq!(phase(&l, 12, None), Err(BudgetError::Profile));
        assert_eq!(phase(&l, 12, Some(&[0; 12])), Err(BudgetError::Profile));
        let mut neg = vec![10; 12];
        neg[3] = -1;
        assert_eq!(phase(&l, 12, Some(&neg)), Err(BudgetError::Profile));
    }

    #[test]
    fn monthly_entry_sets_the_annual() {
        let l = line(Phasing::Monthly, 0, (1..=12).collect());
        assert_eq!(normalize(&l, 12, None).unwrap().annual, 78);
        assert_eq!(
            phase(&line(Phasing::Monthly, 0, vec![1]), 12, None),
            Err(BudgetError::Months)
        );
    }

    #[test]
    fn uplift_rounds_half_away_from_zero() {
        assert_eq!(uplift(10_000, 500), Ok(10_500));
        assert_eq!(uplift(333, 1_000), Ok(366)); // 366.3
        assert_eq!(uplift(5, 1_000), Ok(6)); // 5.5
        assert_eq!(uplift(-5, 1_000), Ok(-6));
        assert_eq!(uplift(10_000, -10_000), Ok(0));
    }

    #[test]
    fn preview_takes_the_reference_plus_a_percentage() {
        let mut reference = vec![0; 12];
        reference[0] = 1_000;
        reference[1] = 3_000;
        let item = PreviewItem {
            line: line(Phasing::Monthly, 0, vec![0; 12]),
            reference: reference.clone(),
            uplift_bps: Some(1_000),
        };
        let l = preview(&item).line.unwrap();
        assert_eq!(
            (l.phasing, l.annual, l.months[0], l.months[1]),
            (Phasing::Profile, 4_400, 1_100, 3_300)
        );
        let empty = PreviewItem {
            reference: vec![0; 12],
            ..item
        };
        let l = preview(&empty).line.unwrap();
        assert_eq!((l.phasing, l.annual), (Phasing::Even, 0));
        let bad = PreviewItem {
            line: line(Phasing::Profile, 10, vec![]),
            reference: vec![0; 12],
            uplift_bps: None,
        };
        assert_eq!(
            preview(&bad).error.as_deref(),
            Some("globalBudget.errors.profile")
        );
    }

    proptest! {
        #[test]
        fn phasing_never_creates_nor_destroys_a_cent(
            annual in -1_000_000_000_000i64..1_000_000_000_000,
            profile in proptest::collection::vec(0i64..1_000_000_000, 12),
        ) {
            let even = normalize(&line(Phasing::Even, annual, vec![]), 12, None).unwrap();
            prop_assert_eq!(even.annual, annual);
            if profile.iter().any(|m| *m > 0) {
                let p = normalize(&line(Phasing::Profile, annual, vec![]), 12, Some(&profile)).unwrap();
                prop_assert_eq!(p.annual, annual);
            }
        }
    }
}
