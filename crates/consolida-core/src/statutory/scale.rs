//! Integration of the balances: each entity at its integration factor,
//! intragroup partners kept only for the part both sides integrate.

use std::collections::BTreeMap;

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::balance::Entry;

/// Account prefix of the dividends received from the subsidiaries.
pub const DIVIDENDS_PREFIX: &str = "7321";

/// Rounds a fraction of cents to the nearest cent (half away from zero).
pub fn part(d: Decimal) -> i64 {
    d.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_i64()
        .unwrap_or(0)
}

/// `amounts × f`, rounded by the largest remainder so that the sum is
/// `round(f × Σ amounts)`.
pub fn scale(amounts: &[i64], f: Decimal) -> Vec<i64> {
    if f == Decimal::ONE {
        return amounts.to_vec();
    }
    let exact: Vec<Decimal> = amounts.iter().map(|a| Decimal::from(*a) * f).collect();
    let mut out: Vec<i64> = exact.iter().map(|x| x.floor().to_i64().unwrap_or(0)).collect();
    let target = part(exact.iter().copied().sum());
    let mut missing = target - out.iter().sum::<i64>();
    let mut order: Vec<usize> = (0..amounts.len()).collect();
    order.sort_by(|a, b| {
        let fa = exact[*a] - exact[*a].floor();
        let fb = exact[*b] - exact[*b].floor();
        fb.cmp(&fa).then(a.cmp(b))
    });
    for i in order {
        if missing <= 0 {
            break;
        }
        out[i] += 1;
        missing -= 1;
    }
    out
}

/// Integrated entries and the intragroup dividends found.
pub struct Integrated {
    pub entries: Vec<Entry>,
    /// Dividends received from a group entity: (receiver, payer, code,
    /// integrated cents).
    pub dividends: Vec<(String, String, String, i64)>,
}

/// Integrates `entries` at the factors (entities absent or at 0 are left
/// out).
pub fn integrate(entries: &[Entry], factors: &BTreeMap<String, Decimal>) -> Integrated {
    let f = |e: &str| factors.get(e).copied().unwrap_or_default();
    let mut by_entity: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, e) in entries.iter().enumerate() {
        if !f(&e.entity).is_zero() {
            by_entity.entry(e.entity.as_str()).or_default().push(i);
        }
    }
    let mut out = Integrated {
        entries: Vec::new(),
        dividends: Vec::new(),
    };
    for (entity, idx) in by_entity {
        let fx = f(entity);
        let amounts: Vec<i64> = idx.iter().map(|i| entries[*i].cents).collect();
        for (i, cents) in idx.iter().zip(scale(&amounts, fx)) {
            let src = &entries[*i];
            let partner = src
                .partner
                .as_deref()
                .filter(|p| *p != entity && factors.contains_key(*p));
            if let (Some(p), true) = (partner, src.code.starts_with(DIVIDENDS_PREFIX)) {
                out.dividends
                    .push((entity.to_owned(), p.to_owned(), src.code.clone(), cents));
                out.entries.push(Entry {
                    partner: None,
                    cents,
                    ..src.clone()
                });
                continue;
            }
            let fp = partner.map(f).unwrap_or_default();
            if fp.is_zero() {
                out.entries.push(Entry {
                    partner: None,
                    cents,
                    ..src.clone()
                });
                continue;
            }
            // Both sides keep `original × min(fx, fp)` with the partner.
            let kept = if fp < fx {
                part(Decimal::from(src.cents) * fp)
            } else {
                cents
            };
            out.entries.push(Entry {
                cents: kept,
                ..src.clone()
            });
            if kept != cents {
                out.entries.push(Entry {
                    partner: None,
                    cents: cents - kept,
                    ..src.clone()
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaling_keeps_the_rounded_total() {
        let f = Decimal::new(3333, 4);
        let out = scale(&[100, 100, 100, -301], f);
        assert_eq!(out.iter().sum::<i64>(), part(Decimal::from(-1) * f));
        assert_eq!(scale(&[5, -5], Decimal::ONE), vec![5, -5]);
    }

    #[test]
    fn partners_keep_the_common_part() {
        let factors: BTreeMap<String, Decimal> = [
            ("A".to_owned(), Decimal::ONE),
            ("B".to_owned(), Decimal::new(4, 1)),
        ]
        .into();
        let e = |entity: &str, partner: &str, cents| Entry {
            entity: entity.into(),
            code: "3481".into(),
            partner: Some(partner.into()),
            cents,
        };
        let out = integrate(&[e("A", "B", 1000), e("B", "A", -1000)], &factors);
        let with_partner: i64 = out
            .entries
            .iter()
            .filter(|x| x.entity == "A" && x.partner.is_some())
            .map(|x| x.cents)
            .sum();
        assert_eq!(with_partner, 400);
        let b: i64 = out
            .entries
            .iter()
            .filter(|x| x.entity == "B")
            .map(|x| x.cents)
            .sum();
        assert_eq!(b, -400);
    }
}
