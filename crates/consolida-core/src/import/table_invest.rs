//! Cells specific to the import of planned investments (v1.7.1): the VAT
//! rate and the payment schedule.

use super::number::parse_amount;
use super::period::{parse_label, Label};
use crate::assets::investment::{Payment, FULL};

/// « 20 », « 20 % », « 7,5 % » → basis points (0 to 100 %).
pub fn vat(text: &str) -> Option<i64> {
    let v = parse_amount(&text.replace('%', "")).ok().flatten()?;
    (0..=FULL).contains(&v).then_some(v)
}

/// `AAAA-MM` of a month label with its year.
fn month(text: &str) -> Option<String> {
    match parse_label(text.trim())? {
        Label::Month { month, year: Some(y) } => Some(format!("{y:04}-{month:02}")),
        _ => None,
    }
}

/// « 01/2027 : 40 % ; 03/2027 : 60 % » → payments; an empty cell gives
/// no schedule (paid in full in the month put in service). The total is
/// checked with the investment.
pub fn schedule(text: &str) -> Option<Vec<Payment>> {
    let mut out = Vec::new();
    for part in text.split([';', '\n']).map(str::trim).filter(|p| !p.is_empty()) {
        let (period, share) = part.rsplit_once([':', '='])?;
        out.push(Payment {
            period: month(period)?,
            bps: vat(share)?,
        });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rates_and_schedules() {
        assert_eq!(vat("20 %"), Some(2_000));
        assert_eq!(vat("7,5"), Some(750));
        assert_eq!(vat("120"), None);
        assert_eq!(schedule(""), Some(vec![]));
        let s = schedule("01/2027 : 40 % ; 2027-03 = 60").unwrap_or_default();
        assert_eq!(
            s,
            vec![
                Payment {
                    period: "2027-01".into(),
                    bps: 4_000
                },
                Payment {
                    period: "2027-03".into(),
                    bps: 6_000
                },
            ]
        );
        assert_eq!(schedule("janvier : 40"), None);
        assert_eq!(schedule("01/2027"), None);
    }
}
