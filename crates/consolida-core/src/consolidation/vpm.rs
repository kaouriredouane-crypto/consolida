//! Volume, mix and price effects of a variance (PRD EX-A03), decision of
//! the owner (03/12/2026), for an account linked to an activity driver:
//!
//! - volume = (Q compare − Q reference) × average reference price;
//! - mix    = Σ Q compare(BU) × reference price(BU) − Q compare × average
//!   reference price;
//! - price  = Σ Q compare(BU) × (compare price(BU) − reference price(BU)).
//!
//! The three effects add up to the variance to the cent: they are computed
//! in decimals, then rounded once by the largest remainder method.

use rust_decimal::Decimal;

/// Amounts (cents) and quantities (driver hundredths) of one BU.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct BuFigures {
    pub reference: i64,
    pub compare: i64,
    pub qty_reference: Decimal,
    pub qty_compare: Decimal,
}

/// The three effects, in cents; `None` without a reference quantity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Effects {
    pub volume: i64,
    pub mix: i64,
    pub price: i64,
}

/// Splits `Σ compare − Σ reference` into volume, mix and price effects.
pub(crate) fn split(bus: &[BuFigures]) -> Option<Effects> {
    let qb: Decimal = bus.iter().map(|b| b.qty_reference).sum();
    if qb.is_zero() {
        return None;
    }
    let qa: Decimal = bus.iter().map(|b| b.qty_compare).sum();
    let budget: i64 = bus.iter().map(|b| b.reference).sum();
    let actual: i64 = bus.iter().map(|b| b.compare).sum();
    let variance = actual.checked_sub(budget)?;
    let avg = Decimal::from(budget).checked_div(qb)?;
    let volume = (qa - qb).checked_mul(avg)?;
    // A BU without a reference quantity is valued at the average price.
    let at_reference_price: Decimal = bus
        .iter()
        .map(|b| {
            let price = if b.qty_reference.is_zero() {
                avg
            } else {
                Decimal::from(b.reference)
                    .checked_div(b.qty_reference)
                    .unwrap_or(avg)
            };
            b.qty_compare.checked_mul(price).unwrap_or(Decimal::ZERO)
        })
        .sum();
    let mix = at_reference_price - qa.checked_mul(avg)?;
    // Σ compare − Σ Q compare × reference price: the price effect, and the
    // amounts of BUs without quantity, so that the identity holds exactly.
    let price = Decimal::from(variance) - volume - mix;
    let [volume, mix, price] = round_to(variance, [volume, mix, price])?;
    Some(Effects { volume, mix, price })
}

/// Rounds decimal parts to cents so that they add up to `total` exactly
/// (largest remainder: floors, then the missing cents to the largest
/// fractional parts).
fn round_to(total: i64, parts: [Decimal; 3]) -> Option<[i64; 3]> {
    let floors: Vec<Decimal> = parts.iter().map(|p| p.floor()).collect();
    let mut out = [0i64; 3];
    for (o, f) in out.iter_mut().zip(&floors) {
        *o = i64::try_from(*f).ok()?;
    }
    let missing = total.checked_sub(out.iter().sum())?;
    let mut order: Vec<usize> = (0..3).collect();
    order.sort_by(|a, b| {
        (parts[*b] - floors[*b])
            .cmp(&(parts[*a] - floors[*a]))
            .then(a.cmp(b))
    });
    for i in order.into_iter().take(usize::try_from(missing.max(0)).ok()?) {
        out[i] += 1;
    }
    (out.iter().sum::<i64>() == total).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn bu(reference: i64, compare: i64, qb: i64, qa: i64) -> BuFigures {
        BuFigures {
            reference,
            compare,
            qty_reference: Decimal::from(qb),
            qty_compare: Decimal::from(qa),
        }
    }

    #[test]
    fn tuition_fees_split_into_headcount_and_average_fee() {
        // Budget 100 students × 50 000 = 5 000 000; actual 110 × 52 000.
        let e = split(&[bu(5_000_000, 5_720_000, 100, 110)]).unwrap();
        assert_eq!(e.volume, 500_000);
        assert_eq!(e.mix, 0);
        assert_eq!(e.price, 220_000);
    }

    #[test]
    fn a_shift_towards_cheaper_programmes_is_a_mix_effect() {
        // Same total headcount and prices, more students in the cheap BU.
        let e = split(&[bu(1_000_000, 500_000, 10, 5), bu(500_000, 750_000, 10, 15)]).unwrap();
        assert_eq!(e.volume, 0);
        assert_eq!(e.price, 0);
        assert_eq!(e.mix, -250_000);
    }

    #[test]
    fn no_reference_quantity_means_no_split() {
        assert_eq!(split(&[bu(100, 200, 0, 5)]), None);
    }

    #[test]
    fn rounding_keeps_the_exact_variance() {
        let e = split(&[bu(1_000, 1_001, 3, 7), bu(333, 0, 0, 1)]).unwrap();
        assert_eq!(e.volume + e.mix + e.price, 1_001 - 1_333);
    }

    proptest! {
        #[test]
        fn effects_always_add_up_to_the_variance(
            bus in prop::collection::vec((-10_000_000i64..10_000_000, -10_000_000i64..10_000_000, 0i64..50_000, 0i64..50_000), 1..6)
        ) {
            let figures: Vec<BuFigures> = bus.iter().map(|&(r, c, qb, qa)| bu(r, c, qb, qa)).collect();
            let variance: i64 = figures.iter().map(|b| b.compare - b.reference).sum();
            if let Some(e) = split(&figures) {
                prop_assert_eq!(e.volume + e.mix + e.price, variance);
            } else {
                prop_assert!(figures.iter().all(|b| b.qty_reference.is_zero()));
            }
        }
    }
}
