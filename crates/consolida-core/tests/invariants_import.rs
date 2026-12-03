//! Import invariants: every amount written in a French, Moroccan or
//! English format reads back to the same cents.

use consolida_core::import::number::parse_amount;
use proptest::prelude::*;

/// Formats cents with a thousands separator and a decimal separator.
fn format(cents: i64, thousands: &str, decimal: &str, negative_style: u8, suffix: &str) -> String {
    let abs = cents.unsigned_abs();
    let units = (abs / 100).to_string();
    let mut grouped = String::new();
    for (i, c) in units.chars().enumerate() {
        if i > 0 && (units.len() - i) % 3 == 0 {
            grouped.push_str(thousands);
        }
        grouped.push(c);
    }
    let body = format!("{grouped}{decimal}{:02}{suffix}", abs % 100);
    match (cents < 0, negative_style) {
        (false, _) => body,
        (true, 0) => format!("-{body}"),
        (true, 1) => format!("({body})"),
        (true, _) => format!("{body}-"),
    }
}

proptest! {
    #[test]
    fn formatted_amounts_read_back_exactly(
        cents in -10_000_000_000_000i64..10_000_000_000_000,
        style in 0usize..4,
        negative in 0u8..3,
        suffix in prop::sample::select(vec!["", " MAD", " DH", " Dhs"]),
    ) {
        let (thousands, decimal) = [(" ", ","), ("\u{a0}", ","), ("\u{202f}", ","), (",", ".")][style];
        let text = format(cents, thousands, decimal, negative, suffix);
        prop_assert_eq!(parse_amount(&text), Ok(Some(cents)), "{}", text);
    }
}
