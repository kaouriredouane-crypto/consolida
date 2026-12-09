use super::*;
use crate::assets::day;

fn e(customer: &str, piece: &str, date: &str, due: Option<&str>, amount: i64, letter: Option<&str>) -> LedgerEntry {
    LedgerEntry {
        customer: customer.into(),
        piece: piece.into(),
        date: date.into(),
        due: due.map(Into::into),
        amount,
        letter: letter.map(Into::into),
        row: 0,
    }
}

fn at(s: &str) -> i64 {
    day(s).unwrap_or(0)
}

#[test]
fn buckets_follow_the_days_past_due() {
    assert_eq!(bucket(-5), 0);
    assert_eq!(bucket(0), 0);
    assert_eq!(bucket(1), 1);
    assert_eq!(bucket(30), 1);
    assert_eq!(bucket(31), 2);
    assert_eq!(bucket(90), 3);
    assert_eq!(bucket(91), 4);
    assert_eq!(bucket(360), 5);
    assert_eq!(bucket(361), 6);
}

#[test]
fn payments_settle_the_oldest_invoices_first() {
    let entries = vec![
        e("C1", "F1", "2027-01-10", Some("2027-02-09"), 100_00, None),
        e("C1", "F2", "2027-02-10", Some("2027-03-12"), 200_00, None),
        e("C1", "F3", "2027-03-20", Some("2027-04-19"), 50_00, None),
        e("C1", "R1", "2027-03-01", None, -150_00, None),
    ];
    let lines = age(&entries, at("2027-03-31"));
    assert_eq!(lines.len(), 1);
    let l = &lines[0];
    // F1 settled, F2 left with 150 (19 days past due), F3 not due.
    assert_eq!(l.buckets[0], 50_00);
    assert_eq!(l.buckets[1], 150_00);
    assert_eq!(l.credit, 0);
    assert_eq!(l.total(), 200_00);
    assert_eq!(l.overdue(), 150_00);
    assert_eq!(l.total(), entries.iter().map(|x| x.amount).sum::<i64>());
}

#[test]
fn matching_codes_settle_their_own_invoices_and_later_entries_are_ignored() {
    let entries = vec![
        e("C1", "F1", "2026-01-10", None, 100_00, None),
        e("C1", "F2", "2027-01-10", None, 300_00, Some("A")),
        e("C1", "R2", "2027-02-01", None, -300_00, Some("A")),
        e("C2", "F9", "2027-03-01", None, 80_00, None),
        e("C2", "R9", "2027-04-02", None, -80_00, None),
    ];
    let lines = age(&entries, at("2027-03-31"));
    // F1 stays open (over 360 days), F2 matched with R2, C2's payment
    // comes after the date.
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].buckets[6], 100_00);
    assert_eq!(lines[0].total(), 100_00);
    assert_eq!(lines[1].buckets[1], 80_00);
}

#[test]
fn an_overpayment_is_an_unapplied_credit() {
    let entries = vec![
        e("C1", "F1", "2027-01-10", None, 100_00, None),
        e("C1", "R1", "2027-01-20", None, -130_00, None),
    ];
    let lines = age(&entries, at("2027-03-31"));
    assert_eq!(lines[0].buckets, [0; BUCKETS]);
    assert_eq!(lines[0].credit, -30_00);
    assert_eq!(lines[0].total(), -30_00);
}

#[test]
fn a_settled_customer_is_left_out() {
    let entries = vec![
        e("C1", "F1", "2027-01-10", None, 100_00, Some("B")),
        e("C1", "R1", "2027-01-20", None, -100_00, Some("B")),
    ];
    assert!(age(&entries, at("2027-03-31")).is_empty());
}

#[test]
fn dso_of_the_invoices() {
    let entries = vec![
        e("C1", "F0", "2026-03-01", None, 999_00, None),
        e("C1", "F1", "2026-06-01", None, 365_00, None),
        e("C1", "F2", "2027-01-01", None, 365_00, None),
    ];
    let s = sales(&entries, at("2027-03-31"));
    assert_eq!(s.get("C1"), Some(&730_00));
    // 100 outstanding over 730 invoiced in 365 days: 50 days.
    assert_eq!(dso(100_00, 730_00), Some(500));
    assert_eq!(dso(-1, 730_00), None);
    assert_eq!(dso(100_00, 0), None);
    assert_eq!(share_bps(25, 100), Some(2_500));
    assert_eq!(share_bps(25, 0), None);
}

proptest::proptest! {
    /// Aging creates and destroys no cent: the aged balance of each
    /// customer equals the sum of its entries up to the date.
    #[test]
    fn aging_keeps_every_cent(
        rows in proptest::collection::vec((0u8..4, 0i64..200, -500_00i64..800_00, 0u8..3, 0u8..90), 0..40)
    ) {
        let entries: Vec<LedgerEntry> = rows
            .iter()
            .enumerate()
            .map(|(i, (c, d, amount, l, due))| {
                let date = crate::assets::date(at("2027-01-01") + d);
                let due = crate::assets::date(at("2027-01-01") + d + i64::from(*due));
                e(
                    &format!("C{c}"),
                    &format!("P{i}"),
                    &date,
                    Some(&due),
                    *amount,
                    match l { 0 => None, 1 => Some("A"), _ => Some("B") },
                )
            })
            .collect();
        let cut = at("2027-05-01");
        let lines = age(&entries, cut);
        for c in 0..4 {
            let code = format!("C{c}");
            let expected: i64 = entries
                .iter()
                .filter(|x| x.customer == code && day(&x.date).unwrap_or(0) <= cut)
                .map(|x| x.amount)
                .sum();
            let got = lines.iter().find(|l| l.customer == code).map_or(0, AgedLine::total);
            proptest::prop_assert_eq!(got, expected);
        }
        for l in &lines {
            proptest::prop_assert!(l.buckets.iter().all(|b| *b >= 0));
            proptest::prop_assert!(l.credit <= 0);
        }
    }
}
