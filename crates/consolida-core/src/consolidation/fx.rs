//! Currency conversion (EX-C31): rate of the version's type for the month;
//! failing that, the closest known rate of the same type (earlier first),
//! flagged as a warning (decision of the owner, 03/12/2026).

use std::collections::{BTreeMap, HashMap};
use std::str::FromStr;

use rust_decimal::{Decimal, RoundingStrategy};

use super::dataset::parse_period;
use crate::project::settings::CurrencyRate;

#[derive(Debug, Clone, Default)]
pub(crate) struct Rates {
    /// (from, to, type) → month → rate (1 from = rate to).
    map: HashMap<(String, String, String), BTreeMap<i32, Decimal>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lookup {
    /// Rate and month of the rate used; `exact` false for a fallback.
    Found {
        rate: Decimal,
        period: i32,
        exact: bool,
    },
    Missing,
}

impl Rates {
    pub fn new(rates: &[CurrencyRate]) -> Self {
        let mut map: HashMap<(String, String, String), BTreeMap<i32, Decimal>> = HashMap::new();
        for r in rates {
            let (Some(period), Ok(rate)) = (parse_period(&r.period), Decimal::from_str(&r.rate)) else {
                continue;
            };
            if rate <= Decimal::ZERO {
                continue;
            }
            map.entry((r.from.clone(), r.to.clone(), r.rate_type.clone()))
                .or_default()
                .insert(period, rate);
        }
        Self { map }
    }

    fn pick(series: &BTreeMap<i32, Decimal>, period: i32) -> Option<(i32, Decimal)> {
        series
            .range(..=period)
            .next_back()
            .or_else(|| series.range(period..).next())
            .map(|(p, r)| (*p, *r))
    }

    /// Rate converting 1 `from` into `to` for `period`; the inverse of a
    /// `to → from` rate is used when only that one is known.
    pub fn lookup(&self, from: &str, to: &str, rate_type: &str, period: i32) -> Lookup {
        if from == to {
            return Lookup::Found {
                rate: Decimal::ONE,
                period,
                exact: true,
            };
        }
        let direct = self
            .map
            .get(&(from.to_owned(), to.to_owned(), rate_type.to_owned()))
            .and_then(|s| Self::pick(s, period));
        let inverse = || {
            self.map
                .get(&(to.to_owned(), from.to_owned(), rate_type.to_owned()))
                .and_then(|s| Self::pick(s, period))
                .and_then(|(p, r)| Decimal::ONE.checked_div(r).map(|inv| (p, inv)))
        };
        // Prefer an exact month, from either direction.
        let found = match (direct, inverse()) {
            (Some(d), _) if d.0 == period => Some(d),
            (_, Some(i)) if i.0 == period => Some(i),
            (Some(d), Some(i)) => Some(if (d.0 - period).abs() <= (i.0 - period).abs() {
                d
            } else {
                i
            }),
            (d, i) => d.or(i),
        };
        match found {
            Some((p, rate)) => Lookup::Found {
                rate,
                period: p,
                exact: p == period,
            },
            None => Lookup::Missing,
        }
    }
}

/// `cents × rate`, rounded half away from zero to the cent.
pub(crate) fn convert(cents: i64, rate: Decimal) -> i64 {
    if rate == Decimal::ONE {
        return cents;
    }
    Decimal::from(cents)
        .checked_mul(rate)
        .map(|v| v.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero))
        .and_then(|v| i64::try_from(v).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rate(from: &str, period: &str, kind: &str, rate: &str) -> CurrencyRate {
        CurrencyRate {
            from: from.into(),
            to: "MAD".into(),
            period: period.into(),
            rate_type: kind.into(),
            rate: rate.into(),
        }
    }

    #[test]
    fn exact_fallback_inverse_and_missing() {
        let r = Rates::new(&[
            rate("EUR", "2026-09", "AVG", "10.85"),
            rate("EUR", "2026-11", "AVG", "10.90"),
        ]);
        let p = |s| parse_period(s).unwrap();
        assert!(matches!(
            r.lookup("EUR", "MAD", "AVG", p("2026-09")),
            Lookup::Found { exact: true, .. }
        ));
        // October: September's rate (earlier first), flagged.
        assert_eq!(
            r.lookup("EUR", "MAD", "AVG", p("2026-10")),
            Lookup::Found {
                rate: Decimal::from_str("10.85").unwrap(),
                period: p("2026-09"),
                exact: false
            }
        );
        // Before any rate: the first one.
        assert!(matches!(
            r.lookup("EUR", "MAD", "AVG", p("2026-01")),
            Lookup::Found { exact: false, .. }
        ));
        // Inverse direction.
        let Lookup::Found { rate: inv, .. } = r.lookup("MAD", "EUR", "AVG", p("2026-09")) else {
            panic!("inverse rate expected");
        };
        assert_eq!(convert(1_085, inv), 100);
        assert_eq!(r.lookup("EUR", "MAD", "BUDGET", p("2026-09")), Lookup::Missing);
        assert_eq!(convert(100_005, Decimal::from_str("0.5").unwrap()), 50_003);
        assert_eq!(convert(-100_005, Decimal::from_str("0.5").unwrap()), -50_003);
    }
}
