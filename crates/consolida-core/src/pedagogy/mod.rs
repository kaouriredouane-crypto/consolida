//! Pedagogical budget (PRD §10): statistical engine (Santé reference
//! workbook) and nominative engine (Architecture reference workbook).
//!
//! Every rule is documented in `RULES.md` (next to this file) with the Excel
//! cell it comes from. Conventions (owner's decisions of 04/12/2026):
//! - hours are stored in ten-thousandths of an hour (`i64`), an exception to
//!   CLAUDE.md C5 for this module only;
//! - amounts are stored in cents; intermediate values are `Decimal`, with no
//!   rounding until a line of the engine is converted to cents and hours;
//! - every total is the sum of the rounded lines it comes from, so that the
//!   parts always add up to the total (invariant 4).

pub mod blank;
pub mod bridge;
pub mod compare;
pub mod concordance;
pub mod export;
pub mod nominal;
pub mod nominal_report;
pub mod stat;
pub mod stat_report;
pub mod steering;
pub mod switch;
pub mod validate;
pub mod workbook;

#[cfg(test)]
mod tests;

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

/// Ten-thousandths of an hour per hour.
pub const HOUR: i64 = 10_000;
/// Ratios are returned in millionths (1 000 000 = 100 %).
pub const PPM: i64 = 1_000_000;

/// Hours (in ten-thousandths) as a decimal number of hours.
pub fn hours_dec(h: i64) -> Decimal {
    Decimal::new(h, 4)
}

/// Cents as a decimal number of currency units.
pub fn money_dec(cents: i64) -> Decimal {
    Decimal::new(cents, 2)
}

/// Excel `ROUND(x; 0)`: half away from zero.
pub fn excel_round(x: Decimal) -> Decimal {
    x.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
}

/// Integer part of an already rounded decimal (saturating).
pub fn int_of(x: Decimal) -> i64 {
    x.trunc()
        .to_i64()
        .unwrap_or(if x.is_sign_negative() { i64::MIN } else { i64::MAX })
}

/// Saturating conversion of a decimal scaled by `10^dp` to an integer,
/// rounded half away from zero.
fn scaled(x: Decimal, dp: u32) -> i64 {
    let factor = Decimal::from(10_i64.pow(dp));
    x.checked_mul(factor)
        .map(|v| v.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero))
        .and_then(|v| v.to_i64())
        .unwrap_or(if x.is_sign_negative() { i64::MIN } else { i64::MAX })
}

/// Decimal hours → ten-thousandths of an hour.
pub fn to_hours(x: Decimal) -> i64 {
    scaled(x, 4)
}

/// Decimal currency units → cents.
pub fn to_cents(x: Decimal) -> i64 {
    scaled(x, 2)
}

/// Decimal ratio → millionths.
pub fn to_ppm(x: Decimal) -> i64 {
    scaled(x, 6)
}

/// `num ÷ den` in millionths, 0 when the denominator is zero (Excel `IF(den>0…;0)`).
pub fn ratio_ppm(num: i64, den: i64) -> i64 {
    if den == 0 {
        return 0;
    }
    to_ppm(Decimal::from(num) / Decimal::from(den))
}

/// `num ÷ den` rounded to the nearest integer unit, 0 on a zero denominator.
pub fn per(num: i64, den: i64, scale_num: u32, scale_out: u32) -> i64 {
    if den == 0 {
        return 0;
    }
    let n = Decimal::new(num, scale_num);
    scaled(n / Decimal::from(den), scale_out)
}

/// Withholding tax method (EX-PE23, decision of 04/12/2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum RasMethod {
    /// Withholding = net × rate (Santé « Majoration »).
    Majoration,
    /// Withholding = net × rate ÷ (1 − rate), i.e. cost = net ÷ (1 − rate).
    Brut,
}

impl RasMethod {
    /// Factor applied to the net amount to obtain the withholding (R-S31).
    pub fn factor(self, rate: Decimal) -> Decimal {
        match self {
            RasMethod::Majoration => rate,
            RasMethod::Brut => {
                let rest = Decimal::ONE - rate;
                if rest <= Decimal::ZERO {
                    Decimal::ZERO
                } else {
                    rate / rest
                }
            }
        }
    }
}

/// A warning of the pedagogical engines: the computation goes on as in
/// Excel, but the user is told (RULES.md §3.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedWarning {
    /// i18n key under `pedagogy.warnings`.
    pub code: String,
    /// What it is about (teacher code, line id, cohort…).
    pub subject: String,
    /// Source line (assignment or curriculum line), when there is one.
    pub line: Option<String>,
}

impl PedWarning {
    pub fn new(code: &str, subject: impl Into<String>, line: Option<String>) -> Self {
        Self {
            code: code.to_owned(),
            subject: subject.into(),
            line,
        }
    }
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn excel_rounding_goes_away_from_zero() {
        assert_eq!(excel_round(Decimal::new(25, 1)), Decimal::from(3));
        assert_eq!(excel_round(Decimal::new(-25, 1)), Decimal::from(-3));
        assert_eq!(to_cents(Decimal::new(1_005, 3)), 101);
        assert_eq!(to_hours(Decimal::new(537_082_066_869_301, 13)), 537_082);
    }

    #[test]
    fn withholding_factors_follow_the_reference_files() {
        let rate = Decimal::new(3, 1);
        assert_eq!(RasMethod::Majoration.factor(rate), rate);
        // 0.3 ÷ 0.7: cost = net ÷ (1 − 30 %).
        let f = RasMethod::Brut.factor(rate);
        assert_eq!((Decimal::ONE + f).round_dp(6), Decimal::new(1_428_571, 6));
        assert_eq!(ratio_ppm(1, 3), 333_333);
        assert_eq!(ratio_ppm(1, 0), 0);
    }
}
