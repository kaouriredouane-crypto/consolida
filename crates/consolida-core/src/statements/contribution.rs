//! Contribution of each entity to the consolidated figures (v1.5.2, owner's
//! decision 08/12/2026: after eliminations). An entity contributes its own
//! balances plus the eliminations booked on its side of each pair, its
//! reciprocity gaps and its translation difference, so that the
//! contributions add up to the consolidated amount.

use super::esg::{revenue, tfr};
use super::{build, Item};
use crate::balance::Balance;

/// Lines of the entity in column `col`, after its eliminations.
pub fn entity_items(balance: &Balance, col: usize) -> Vec<Item> {
    balance
        .lines
        .iter()
        .map(|((kind, code), l)| {
            let elim = balance
                .eliminations_by_entity
                .get(&(*kind, code.clone()))
                .and_then(|v| v.get(col))
                .copied()
                .unwrap_or(0);
            Item {
                kind: *kind,
                code: code.clone(),
                cents: l.entities.get(col).copied().unwrap_or(0) + elim,
            }
        })
        .collect()
}

/// Contribution of an entity: revenue, value added, EBITDA, net result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Contribution {
    pub revenue: i64,
    pub value_added: i64,
    pub ebitda: i64,
    pub net_result: i64,
}

pub fn contribution(items: &[Item]) -> Contribution {
    let s = build(items);
    let t = tfr(&s);
    let get = |k: &str| t.iter().find(|f| f.key == k).map_or(0, |f| f.value);
    Contribution {
        revenue: revenue(&s),
        value_added: get("valueAdded"),
        ebitda: get("ebitda"),
        net_result: get("netResult"),
    }
}

/// The contribution of every column of `balance`.
pub fn contributions(balance: &Balance, width: usize) -> Vec<Contribution> {
    (0..width)
        .map(|c| contribution(&entity_items(balance, c)))
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::balance::{consolidate, Entry};

    fn consolidated(b: &Balance) -> Vec<Item> {
        b.lines
            .iter()
            .map(|((kind, code), l)| Item {
                kind: *kind,
                code: code.clone(),
                cents: l.consolidated(),
            })
            .collect()
    }

    fn names() -> Vec<String> {
        vec!["A".into(), "B".into(), "C".into()]
    }

    #[test]
    fn an_intragroup_sale_is_removed_from_the_seller_and_the_buyer() {
        let e = |entity: &str, code: &str, partner: Option<&str>, cents: i64| Entry {
            entity: entity.into(),
            code: code.into(),
            partner: partner.map(Into::into),
            cents,
        };
        let entries = [
            e("A", "7121", None, -1_000),
            e("A", "7124", Some("B"), -300),
            e("B", "6134", Some("A"), 250),
            e("B", "7121", None, -500),
        ];
        let b = consolidate(&names(), &entries, 4);
        let c = contributions(&b, 3);
        assert_eq!(c[0].revenue, 1_000);
        assert_eq!(c[1].revenue, 500);
        // The 50 gap stays with the seller, on its own result line.
        assert_eq!(c[0].net_result, 1_050);
        assert_eq!(c[1].net_result, 500);
        let total = contribution(&consolidated(&b));
        assert_eq!(c.iter().map(|x| x.net_result).sum::<i64>(), total.net_result);
        assert_eq!(c.iter().map(|x| x.revenue).sum::<i64>(), total.revenue);
    }

    fn entry() -> impl Strategy<Value = Entry> {
        let codes = prop::sample::select(vec![
            "7111", "7121", "7124", "6111", "6134", "6171", "6193", "6311", "7381", "6513", "7513", "6701",
            "7191",
        ]);
        let ents = prop::sample::select(vec!["A", "B", "C"]);
        let partner = prop::option::of(prop::sample::select(vec!["A", "B", "C"]));
        (ents, codes, partner, -100_000i64..100_000).prop_map(|(e, c, p, cents)| Entry {
            entity: e.into(),
            code: c.into(),
            partner: p.map(Into::into),
            cents,
        })
    }

    proptest! {
        // CLAUDE.md §6.1: the contributions add up to the consolidated
        // figures, cent for cent.
        #[test]
        fn contributions_add_up_to_the_consolidated_figures(
            entries in prop::collection::vec(entry(), 0..40)
        ) {
            let b = consolidate(&names(), &entries, 4);
            let c = contributions(&b, 3);
            let total = contribution(&consolidated(&b));
            prop_assert_eq!(c.iter().map(|x| x.revenue).sum::<i64>(), total.revenue);
            prop_assert_eq!(c.iter().map(|x| x.value_added).sum::<i64>(), total.value_added);
            prop_assert_eq!(c.iter().map(|x| x.ebitda).sum::<i64>(), total.ebitda);
            prop_assert_eq!(c.iter().map(|x| x.net_result).sum::<i64>(), total.net_result);
        }
    }
}
