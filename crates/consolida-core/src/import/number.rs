//! Amounts typed in source files (EX-I10): French and Moroccan formats
//! (space or no-break space between thousands, decimal comma), English
//! formats, negatives in parentheses or with a trailing minus, « MAD » or
//! « DH » suffixes. Parsed exactly (decimal), never through a float.

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::money::JS_MAX_SAFE_CENTS;

/// Why a cell is not an amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmountError {
    NotANumber,
    TooLarge,
}

const CURRENCIES: [&str; 8] = ["dirhams", "dirham", "dhs", "mad", "dh", "eur", "€", "usd"];

/// Parses a cell into cents. `Ok(None)` for an empty cell or a dash.
pub fn parse_amount(raw: &str) -> Result<Option<i64>, AmountError> {
    let mut s: String = raw
        .trim()
        .chars()
        .filter(|c| !matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}' | '\'' | '’' | '\t'))
        .collect::<String>()
        .to_lowercase();
    if s.is_empty() || matches!(s.as_str(), "-" | "–" | "—") {
        return Ok(None);
    }
    // Currency, parentheses and minus signs, in any order:
    // « (12 000) DH », « (12 000 DH) », « 12 000 DH- ».
    let mut negative = false;
    loop {
        let before = s.len();
        if let Some(rest) = CURRENCIES
            .iter()
            .find_map(|c| s.strip_suffix(c).or_else(|| s.strip_prefix(c)))
        {
            s = rest.to_owned();
        }
        if let Some(inner) = s.strip_prefix('(').and_then(|x| x.strip_suffix(')')) {
            negative = !negative;
            s = inner.to_owned();
        }
        for minus in ['-', '−'] {
            if let Some(rest) = s.strip_prefix(minus).or_else(|| s.strip_suffix(minus)) {
                negative = !negative;
                s = rest.to_owned();
            }
        }
        if s.len() == before {
            break;
        }
    }
    if let Some(rest) = s.strip_prefix('+') {
        s = rest.to_owned();
    }
    let value = decimal(&s).ok_or(AmountError::NotANumber)?;
    let cents = (value * Decimal::ONE_HUNDRED)
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_i64()
        .filter(|c| c.unsigned_abs() <= JS_MAX_SAFE_CENTS as u64)
        .ok_or(AmountError::TooLarge)?;
    Ok(Some(if negative { -cents } else { cents }))
}

/// Unsigned decimal with « , » or « . » separators, or scientific notation.
fn decimal(s: &str) -> Option<Decimal> {
    if s.is_empty() {
        return None;
    }
    if s.contains('e') {
        let ok = s
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | '-' | '+'));
        return if ok {
            Decimal::from_scientific(s).ok()
        } else {
            None
        };
    }
    if !s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',')
        || !s.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == ',')
    {
        return None;
    }
    let (commas, dots) = (s.matches(',').count(), s.matches('.').count());
    let normalized = match (commas, dots) {
        (0, 0) => s.to_owned(),
        // Both present: the last one is the decimal separator.
        (_, _) if commas > 0 && dots > 0 => {
            let (thousands, dec) = if s.rfind(',') > s.rfind('.') {
                ('.', ',')
            } else {
                (',', '.')
            };
            if s.matches(dec).count() > 1 {
                return None;
            }
            s.replace(thousands, "").replace(dec, ".")
        }
        // Several identical separators: thousands (« 1.234.567 »).
        (n, 0) | (0, n) if n > 1 => {
            let sep = if commas > 0 { ',' } else { '.' };
            if !thousand_groups(s, sep) {
                return None;
            }
            s.replace(sep, "")
        }
        // One comma or one dot: the decimal separator (French convention).
        _ => s.replace(',', "."),
    };
    normalized.parse::<Decimal>().ok()
}

/// « 1.234.567 »: groups of exactly three digits after the first.
fn thousand_groups(s: &str, sep: char) -> bool {
    let mut parts = s.split(sep);
    let first = parts.next().unwrap_or("");
    !first.is_empty() && first.len() <= 3 && parts.all(|p| p.len() == 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moroccan_and_french_formats() {
        for (input, cents) in [
            ("1 234,50", 123_450),
            ("1\u{a0}234,50", 123_450),
            ("1\u{202f}234,5", 123_450),
            ("(12 000)", -1_200_000),
            ("5 000 DH", 500_000),
            ("5 000,00 MAD", 500_000),
            ("MAD 75", 7_500),
            ("-1 234", -123_400),
            ("1 234-", -123_400),
            ("1.234.567", 123_456_700),
            ("1.234,56", 123_456),
            ("1,234.56", 123_456),
            ("1234.565", 123_457),
            ("-0.005", -1),
            ("0,1", 10),
            ("42", 4_200),
            ("1.5e3", 150_000),
            ("+12", 1_200),
            ("−7", -700),
            ("12 500 Dhs", 1_250_000),
        ] {
            assert_eq!(parse_amount(input), Ok(Some(cents)), "{input}");
        }
    }

    #[test]
    fn empty_cells_and_dashes_are_no_amount() {
        for input in ["", "  ", "-", "—"] {
            assert_eq!(parse_amount(input), Ok(None), "{input:?}");
        }
    }

    #[test]
    fn text_and_formulas_are_not_amounts() {
        for input in [
            "abc",
            "=cmd|' /C calc'!A0",
            "12%",
            "1,2,3.4.5",
            "1.23.4",
            "n/a",
            "12a",
            "(12",
        ] {
            assert_eq!(parse_amount(input), Err(AmountError::NotANumber), "{input}");
        }
        assert_eq!(parse_amount("1e20"), Err(AmountError::TooLarge));
    }
}
