//! Money in integer cents and exact proportional allocation.
//!
//! Rules (CLAUDE.md C5):
//! - amounts are stored and computed as `i64` cents, never as floats;
//! - every arithmetic operation is checked (no silent overflow);
//! - proportional splits use the largest remainder method (Hamilton) so that
//!   the sum of the parts equals the total, to the cent.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Largest integer that JavaScript can represent exactly (2^53 - 1).
/// Amounts crossing the IPC / WASM boundary must stay within this bound.
pub const JS_MAX_SAFE_CENTS: i64 = 9_007_199_254_740_991;

/// An amount of money, in cents (1/100 of the currency unit).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, type = "number"))]
pub struct Money(i64);

/// Errors raised by money arithmetic.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MoneyError {
    #[error("money arithmetic overflow")]
    Overflow,
    #[error("amount exceeds the range exchangeable with the user interface")]
    OutOfInterfaceRange,
}

impl Money {
    pub const ZERO: Money = Money(0);

    /// Builds an amount from a number of cents.
    pub const fn from_cents(cents: i64) -> Self {
        Money(cents)
    }

    /// Builds an amount from whole units (e.g. MAD), checked.
    pub fn from_units(units: i64) -> Result<Self, MoneyError> {
        units.checked_mul(100).map(Money).ok_or(MoneyError::Overflow)
    }

    /// Number of cents.
    pub const fn cents(self) -> i64 {
        self.0
    }

    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    pub const fn is_negative(self) -> bool {
        self.0 < 0
    }

    pub fn checked_add(self, other: Money) -> Result<Money, MoneyError> {
        self.0.checked_add(other.0).map(Money).ok_or(MoneyError::Overflow)
    }

    pub fn checked_sub(self, other: Money) -> Result<Money, MoneyError> {
        self.0.checked_sub(other.0).map(Money).ok_or(MoneyError::Overflow)
    }

    pub fn checked_neg(self) -> Result<Money, MoneyError> {
        self.0.checked_neg().map(Money).ok_or(MoneyError::Overflow)
    }

    pub fn checked_abs(self) -> Result<Money, MoneyError> {
        self.0.checked_abs().map(Money).ok_or(MoneyError::Overflow)
    }

    /// Multiplies by an integer quantity, checked.
    pub fn checked_mul_int(self, factor: i64) -> Result<Money, MoneyError> {
        self.0.checked_mul(factor).map(Money).ok_or(MoneyError::Overflow)
    }

    /// Checked sum of an iterator of amounts.
    pub fn checked_sum<I: IntoIterator<Item = Money>>(items: I) -> Result<Money, MoneyError> {
        items.into_iter().try_fold(Money::ZERO, Money::checked_add)
    }

    /// Ensures the amount can be sent to JavaScript without precision loss.
    pub fn ensure_interface_safe(self) -> Result<Money, MoneyError> {
        if self.0.unsigned_abs() <= JS_MAX_SAFE_CENTS as u64 {
            Ok(self)
        } else {
            Err(MoneyError::OutOfInterfaceRange)
        }
    }
}

/// Errors raised by [`allocate_largest_remainder`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AllocationError {
    #[error("allocation requires at least one target")]
    NoTargets,
    #[error("allocation weights must not be negative")]
    NegativeWeight,
    #[error("allocation weights must not all be zero")]
    ZeroTotalWeight,
    #[error("allocation arithmetic overflow")]
    Overflow,
}

/// Splits `total` proportionally to `weights` with the largest remainder
/// method.
///
/// Guarantees (tested with proptest):
/// - the parts sum exactly to `total` (no cent created or destroyed);
/// - each part differs from its exact share by less than one cent;
/// - a zero weight receives zero;
/// - the result is deterministic: equal remainders favour the lower index.
///
/// The computation is exact: weights are brought to a common decimal scale
/// and the division is done on integers (`i128`), never on floats.
pub fn allocate_largest_remainder(total: Money, weights: &[Decimal]) -> Result<Vec<Money>, AllocationError> {
    if weights.is_empty() {
        return Err(AllocationError::NoTargets);
    }
    if weights.iter().any(|w| w.is_sign_negative() && !w.is_zero()) {
        return Err(AllocationError::NegativeWeight);
    }

    let scale = weights.iter().map(Decimal::scale).max().unwrap_or(0);
    let numerators = weights
        .iter()
        .map(|w| {
            let factor = 10i128
                .checked_pow(scale - w.scale())
                .ok_or(AllocationError::Overflow)?;
            w.mantissa().checked_mul(factor).ok_or(AllocationError::Overflow)
        })
        .collect::<Result<Vec<i128>, _>>()?;

    let weight_sum = numerators
        .iter()
        .try_fold(0i128, |acc, n| acc.checked_add(*n))
        .ok_or(AllocationError::Overflow)?;
    if weight_sum == 0 {
        return Err(AllocationError::ZeroTotalWeight);
    }

    // Work on the absolute value, then restore the sign: the rounding is
    // therefore symmetric for revenues and costs.
    let negative = total.is_negative();
    let magnitude = i128::from(total.cents()).abs();

    let mut parts = Vec::with_capacity(numerators.len());
    let mut remainders = Vec::with_capacity(numerators.len());
    let mut allocated: i128 = 0;
    for (index, numerator) in numerators.iter().enumerate() {
        let product = magnitude
            .checked_mul(*numerator)
            .ok_or(AllocationError::Overflow)?;
        let quotient = product / weight_sum;
        let remainder = product % weight_sum;
        allocated += quotient;
        parts.push(quotient);
        remainders.push((remainder, index));
    }

    // At most `len - 1` cents remain: give them to the largest remainders.
    let leftover = usize::try_from(magnitude - allocated).map_err(|_| AllocationError::Overflow)?;
    remainders.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, index) in remainders.iter().take(leftover) {
        if let Some(part) = parts.get_mut(*index) {
            *part += 1;
        }
    }

    parts
        .into_iter()
        .map(|p| {
            let signed = if negative { -p } else { p };
            i64::try_from(signed)
                .map(Money::from_cents)
                .map_err(|_| AllocationError::Overflow)
        })
        .collect()
}

/// Splits `total` into `count` parts as equal as possible.
pub fn split_evenly(total: Money, count: usize) -> Result<Vec<Money>, AllocationError> {
    if count == 0 {
        return Err(AllocationError::NoTargets);
    }
    allocate_largest_remainder(total, &vec![Decimal::ONE; count])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn d(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn cents(v: &[Money]) -> Vec<i64> {
        v.iter().map(|m| m.cents()).collect()
    }

    #[test]
    fn checked_arithmetic_detects_overflow() {
        let max = Money::from_cents(i64::MAX);
        assert_eq!(max.checked_add(Money::from_cents(1)), Err(MoneyError::Overflow));
        assert_eq!(
            Money::from_cents(i64::MIN).checked_neg(),
            Err(MoneyError::Overflow)
        );
        assert_eq!(Money::from_units(i64::MAX), Err(MoneyError::Overflow));
        assert_eq!(Money::from_units(12).unwrap().cents(), 1_200);
    }

    #[test]
    fn checked_sum_adds_amounts() {
        let total = Money::checked_sum([Money::from_cents(150), Money::from_cents(-50)]).unwrap();
        assert_eq!(total, Money::from_cents(100));
    }

    #[test]
    fn interface_bound_is_enforced() {
        assert!(Money::from_cents(JS_MAX_SAFE_CENTS)
            .ensure_interface_safe()
            .is_ok());
        assert_eq!(
            Money::from_cents(JS_MAX_SAFE_CENTS + 1).ensure_interface_safe(),
            Err(MoneyError::OutOfInterfaceRange)
        );
    }

    #[test]
    fn splits_one_mad_in_three() {
        let parts = split_evenly(Money::from_cents(100), 3).unwrap();
        assert_eq!(cents(&parts), vec![34, 33, 33]);
    }

    #[test]
    fn largest_remainder_wins_the_extra_cent() {
        // Exact shares: 16.66.., 33.33.., 50 → floors 16, 33, 50 (sum 99);
        // the largest remainder (0.66) belongs to the first target.
        let parts = allocate_largest_remainder(Money::from_cents(100), &[d("1"), d("2"), d("3")]).unwrap();
        assert_eq!(cents(&parts), vec![17, 33, 50]);
    }

    #[test]
    fn negative_totals_are_symmetric() {
        let parts = allocate_largest_remainder(Money::from_cents(-100), &[d("1"), d("2"), d("3")]).unwrap();
        assert_eq!(cents(&parts), vec![-17, -33, -50]);
    }

    #[test]
    fn decimal_weights_with_mixed_scales() {
        let parts = allocate_largest_remainder(
            Money::from_cents(1_000_000),
            &[d("12.5"), d("0.375"), d("87.125")],
        )
        .unwrap();
        assert_eq!(
            Money::checked_sum(parts.iter().copied()).unwrap(),
            Money::from_cents(1_000_000)
        );
        assert_eq!(cents(&parts), vec![125_000, 3_750, 871_250]);
    }

    #[test]
    fn zero_weight_gets_nothing() {
        let parts = allocate_largest_remainder(Money::from_cents(101), &[d("0"), d("1"), d("1")]).unwrap();
        assert_eq!(cents(&parts), vec![0, 51, 50]);
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        assert_eq!(
            allocate_largest_remainder(Money::ZERO, &[]),
            Err(AllocationError::NoTargets)
        );
        assert_eq!(
            allocate_largest_remainder(Money::ZERO, &[d("-1"), d("2")]),
            Err(AllocationError::NegativeWeight)
        );
        assert_eq!(
            allocate_largest_remainder(Money::from_cents(5), &[d("0"), d("0")]),
            Err(AllocationError::ZeroTotalWeight)
        );
        assert_eq!(split_evenly(Money::ZERO, 0), Err(AllocationError::NoTargets));
    }

    #[test]
    fn extreme_amounts_do_not_panic() {
        let parts = split_evenly(Money::from_cents(i64::MAX), 7).unwrap();
        assert_eq!(Money::checked_sum(parts).unwrap(), Money::from_cents(i64::MAX));
        let parts = split_evenly(Money::from_cents(i64::MIN + 1), 3).unwrap();
        assert_eq!(
            Money::checked_sum(parts).unwrap(),
            Money::from_cents(i64::MIN + 1)
        );
    }
}
