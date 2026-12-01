//! Use cases exposed identically by the Tauri commands and the WASM
//! bindings, so both backends behave the same way. Inputs coming from the
//! interface are validated here.

use std::str::FromStr;

use rust_decimal::Decimal;

use crate::error::AppError;
use crate::money::{allocate_largest_remainder, Money};

/// Maximum number of targets accepted by an allocation request.
pub const MAX_ALLOCATION_TARGETS: usize = 10_000;
/// Maximum length of a weight written as text.
const MAX_WEIGHT_LEN: usize = 40;

/// Demo snapshot shown by the mock-up and the browser demo mode.
pub fn demo_snapshot() -> crate::demo::DemoSnapshot {
    crate::demo::snapshot()
}

/// Validates the request then allocates `total_cents` proportionally to
/// `weights` (decimal strings, `.` as separator).
pub fn allocate(total_cents: i64, weights: &[String]) -> Result<Vec<Money>, AppError> {
    let total = Money::from_cents(total_cents).ensure_interface_safe()?;
    if weights.len() > MAX_ALLOCATION_TARGETS {
        return Err(AppError::invalid_input("too many allocation targets"));
    }
    let weights = weights
        .iter()
        .map(|w| {
            if w.len() > MAX_WEIGHT_LEN {
                return Err(AppError::invalid_input("weight is too long"));
            }
            Decimal::from_str(w.trim()).map_err(|_| AppError::invalid_input("weight is not a decimal number"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(allocate_largest_remainder(total, &weights)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_valid_input() {
        let parts = allocate(100_000_000, &["12.5".into(), "7".into(), "3.5".into()]).unwrap();
        let cents: Vec<i64> = parts.iter().map(|m| m.cents()).collect();
        assert_eq!(cents, vec![54_347_826, 30_434_783, 15_217_391]);
        assert_eq!(cents.iter().sum::<i64>(), 100_000_000);
    }

    #[test]
    fn rejects_invalid_input() {
        assert_eq!(allocate(100, &["abc".into()]).unwrap_err().code, "INVALID_INPUT");
        assert_eq!(
            allocate(100, &["1".repeat(50)]).unwrap_err().code,
            "INVALID_INPUT"
        );
        assert_eq!(allocate(100, &[]).unwrap_err().code, "ALLOCATION");
        assert_eq!(allocate(i64::MAX, &["1".into()]).unwrap_err().code, "MONEY");
    }
}
