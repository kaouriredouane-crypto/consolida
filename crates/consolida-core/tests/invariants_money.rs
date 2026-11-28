//! Accounting invariant #4 (CLAUDE.md §6): an allocation neither creates nor
//! destroys a single cent. Property-based tests on random inputs.

use consolida_core::{allocate_largest_remainder, split_evenly, Money};
use proptest::prelude::*;
use rust_decimal::Decimal;

fn weight() -> impl Strategy<Value = Decimal> {
    // Up to 1e9 with up to 6 decimals: covers ETP, m², headcounts, percentages.
    (0i64..1_000_000_000_000_000, 0u32..=6).prop_map(|(m, s)| Decimal::new(m, s))
}

fn weights() -> impl Strategy<Value = Vec<Decimal>> {
    prop::collection::vec(weight(), 1..40)
        .prop_filter("at least one positive weight", |w| w.iter().any(|x| !x.is_zero()))
}

/// Amounts up to 10^13 MAD (10^15 cents), positive or negative.
fn amount() -> impl Strategy<Value = Money> {
    (-1_000_000_000_000_000i64..=1_000_000_000_000_000).prop_map(Money::from_cents)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn parts_sum_to_total(total in amount(), w in weights()) {
        let parts = allocate_largest_remainder(total, &w).unwrap();
        prop_assert_eq!(parts.len(), w.len());
        prop_assert_eq!(Money::checked_sum(parts).unwrap(), total);
    }

    #[test]
    fn each_part_is_within_one_cent_of_exact_share(total in amount(), w in weights()) {
        let parts = allocate_largest_remainder(total, &w).unwrap();
        // Exact check on integers: |part × Σw − total × w| < Σw.
        let scaled: Vec<i128> = w
            .iter()
            .map(|x| x.mantissa() * 10i128.pow(6 - x.scale()))
            .collect();
        let sum: i128 = scaled.iter().sum();
        for (part, weight) in parts.iter().zip(&scaled) {
            let diff = (i128::from(part.cents()) * sum - i128::from(total.cents()) * weight).abs();
            prop_assert!(diff < sum, "part {} too far from its exact share", part.cents());
        }
    }

    #[test]
    fn parts_share_the_sign_of_the_total(total in amount(), w in weights()) {
        let parts = allocate_largest_remainder(total, &w).unwrap();
        for (part, weight) in parts.iter().zip(&w) {
            if weight.is_zero() {
                prop_assert!(part.is_zero());
            } else if total.is_negative() {
                prop_assert!(part.cents() <= 0);
            } else {
                prop_assert!(part.cents() >= 0);
            }
        }
    }

    #[test]
    fn allocation_is_deterministic(total in amount(), w in weights()) {
        prop_assert_eq!(
            allocate_largest_remainder(total, &w).unwrap(),
            allocate_largest_remainder(total, &w).unwrap()
        );
    }

    #[test]
    fn even_split_parts_differ_by_at_most_one_cent(total in amount(), n in 1usize..100) {
        let parts = split_evenly(total, n).unwrap();
        let max = parts.iter().map(|m| m.cents()).max().unwrap();
        let min = parts.iter().map(|m| m.cents()).min().unwrap();
        prop_assert!(max - min <= 1);
        prop_assert_eq!(Money::checked_sum(parts).unwrap(), total);
    }
}
