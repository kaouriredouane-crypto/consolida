use proptest::prelude::*;

use super::*;

fn e(entity: &str, code: &str, partner: Option<&str>, cents: i64) -> Entry {
    Entry {
        entity: entity.into(),
        code: code.into(),
        partner: partner.map(Into::into),
        cents,
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn line<'a>(b: &'a Balance, kind: BalanceRowKind, code: &str) -> &'a Line {
    &b.lines[&(kind, code.to_owned())]
}

#[test]
fn lines_are_summed_by_entity_at_the_requested_depth() {
    let entries = [
        e("A", "3421", None, 100),
        e("A", "3428", None, 50),
        e("B", "3421", None, 30),
        e("B", "4411", None, -180),
        e("A", "", None, 7),
    ];
    let b = consolidate(&names(&["A", "B"]), &entries, 3);
    assert_eq!(line(&b, BalanceRowKind::Account, "342").entities, [150, 30]);
    assert_eq!(line(&b, BalanceRowKind::Account, "441").entities, [0, -180]);
    assert_eq!(line(&b, BalanceRowKind::Unclassified, "").entities, [7, 0]);
    let b = consolidate(&names(&["A", "B"]), &entries, 1);
    assert_eq!(line(&b, BalanceRowKind::Account, "3").aggregate(), 180);
    assert!(b.pairs.is_empty());
}

#[test]
fn reciprocal_receivable_and_payable_are_eliminated() {
    // A lends 1 000 to B: A's receivable, B's payable.
    let entries = [
        e("A", "3481", Some("B"), 1_000),
        e("A", "5141", None, -1_000),
        e("B", "4481", Some("A"), -1_000),
        e("B", "5141", None, 1_000),
    ];
    let b = consolidate(&names(&["A", "B"]), &entries, 4);
    assert_eq!(line(&b, BalanceRowKind::Account, "3481").consolidated(), 0);
    assert_eq!(line(&b, BalanceRowKind::Account, "4481").consolidated(), 0);
    assert_eq!(line(&b, BalanceRowKind::Account, "3481").eliminations, -1_000);
    assert!(!b.lines.contains_key(&(BalanceRowKind::SheetGap, String::new())));
    assert_eq!(
        b.pairs,
        [PairCheck {
            side: BalanceSide::Sheet,
            first: "A".into(),
            second: "B".into(),
            first_cents: 1_000,
            second_cents: -1_000,
            eliminated: 1_000,
            gap: 0,
        }]
    );
}

#[test]
fn a_reciprocity_gap_is_isolated_on_its_own_line() {
    // A says 1 000, B only booked 900: the 100 left goes to the gap line;
    // the intragroup lines are cleared.
    let entries = [
        e("A", "3481", Some("B"), 1_000),
        e("B", "4481", Some("A"), -900),
        e("A", "7121", Some("B"), -500),
        e("B", "6131", Some("A"), 500),
    ];
    let b = consolidate(&names(&["A", "B"]), &entries, 4);
    assert_eq!(line(&b, BalanceRowKind::Account, "3481").consolidated(), 0);
    assert_eq!(line(&b, BalanceRowKind::Account, "4481").consolidated(), 0);
    assert_eq!(line(&b, BalanceRowKind::SheetGap, "").consolidated(), 100);
    // The result flows match: no result gap.
    assert!(!b.lines.contains_key(&(BalanceRowKind::ResultGap, String::new())));
    let gaps: Vec<_> = b.pairs.iter().map(|p| (p.side, p.eliminated, p.gap)).collect();
    assert_eq!(
        gaps,
        [(BalanceSide::Sheet, 900, 100), (BalanceSide::Result, 500, 0)]
    );
}

#[test]
fn a_partner_outside_the_perimeter_is_not_eliminated() {
    let entries = [e("A", "3481", Some("Z"), 1_000), e("A", "3481", Some("A"), 5)];
    let b = consolidate(&names(&["A"]), &entries, 4);
    assert_eq!(line(&b, BalanceRowKind::Account, "3481").consolidated(), 1_005);
    assert!(b.pairs.is_empty());
}

#[test]
fn the_translation_difference_has_its_own_line() {
    let mut b = consolidate(&names(&["A", "B"]), &[e("B", "2332", None, 10)], 2);
    let by = BTreeMap::from([("B".to_owned(), -10), ("A".to_owned(), 0)]);
    add_translation(&mut b, &names(&["A", "B"]), &by);
    assert_eq!(line(&b, BalanceRowKind::Translation, "").entities, [0, -10]);
}

fn entry() -> impl Strategy<Value = Entry> {
    (
        0usize..3,
        prop::sample::select(vec!["2332", "3421", "3481", "4411", "4481", "6131", "7121", ""]),
        prop::option::of(0usize..4),
        -1_000_000i64..1_000_000,
    )
        .prop_map(|(ent, code, partner, cents)| {
            let n = ["A", "B", "C", "Z"];
            e(n[ent], code, partner.map(|p| n[p]), cents)
        })
}

proptest! {
    // CLAUDE.md §6.2 and §6.3: Σ entities = aggregate; aggregate −
    // eliminations = consolidation; eliminations create no cent.
    #[test]
    fn eliminations_are_balanced_and_keep_the_total(entries in prop::collection::vec(entry(), 0..40)) {
        let ents = names(&["A", "B", "C"]);
        let b = consolidate(&ents, &entries, 4);
        let raw: i64 = entries.iter().filter(|x| x.entity != "Z").map(|x| x.cents).sum();
        let aggregate: i64 = b.lines.values().map(Line::aggregate).sum();
        let eliminations: i64 = b.lines.values().map(|l| l.eliminations).sum();
        let consolidated: i64 = b.lines.values().map(Line::consolidated).sum();
        prop_assert_eq!(aggregate, raw);
        prop_assert_eq!(eliminations, 0);
        prop_assert_eq!(consolidated, raw);
        for p in &b.pairs {
            prop_assert_eq!(p.gap, p.first_cents + p.second_cents);
        }
        let gaps: i64 = b.lines.iter()
            .filter(|((k, _), _)| matches!(k, BalanceRowKind::SheetGap | BalanceRowKind::ResultGap))
            .map(|(_, l)| l.consolidated())
            .sum();
        prop_assert_eq!(gaps, b.pairs.iter().map(|p| p.gap).sum::<i64>());
        // The eliminations of each line split by entity add up.
        for (k, l) in &b.lines {
            let split: i64 = b.eliminations_by_entity.get(k).map_or(0, |v| v.iter().sum());
            prop_assert_eq!(split, l.eliminations);
        }
    }
}
