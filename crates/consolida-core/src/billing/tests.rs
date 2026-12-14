use super::*;
use crate::assets::day;
use crate::receivables;
use proptest::prelude::*;

fn line(qty_milli: i64, unit_cents: i64, discount_bps: u32, vat_bps: u32) -> DocLine {
    DocLine {
        label: "Frais de scolarité".into(),
        qty_milli,
        unit_cents,
        discount_bps,
        vat_bps,
        account: "7124".into(),
    }
}

fn doc(
    id: &str,
    kind: DocKind,
    number: Option<&str>,
    date: &str,
    due: &str,
    customer: &str,
    lines: Vec<DocLine>,
) -> Document {
    Document {
        entity: "E1".into(),
        id: id.into(),
        kind,
        status: if number.is_some() {
            DocStatus::Issued
        } else {
            DocStatus::Draft
        },
        number: number.map(Into::into),
        date: date.into(),
        due: Some(due.into()),
        customer: customer.into(),
        lines,
        origin: None,
        exemption: String::new(),
        note: String::new(),
    }
}

fn invoice(n: &str, date: &str, due: &str, customer: &str, ht: i64) -> Document {
    doc(
        n,
        DocKind::Invoice,
        Some(n),
        date,
        due,
        customer,
        vec![line(1_000, ht, 0, 2_000)],
    )
}

fn customer() -> Customer {
    Customer {
        entity: "E1".into(),
        code: "C001".into(),
        name: "Clinique Atlas".into(),
        business: true,
        ice: "001234567000089".into(),
        tax_id: String::new(),
        trade_register: String::new(),
        address: String::new(),
        email: String::new(),
        terms_days: 60,
        default_vat_bps: 2_000,
        active: true,
    }
}

fn payment(id: &str, customer: &str, amount: i64, allocations: Vec<(&str, i64)>) -> Payment {
    Payment {
        entity: "E1".into(),
        id: id.into(),
        date: "2027-03-01".into(),
        customer: customer.into(),
        amount,
        mode: PaymentMode::Transfer,
        reference: String::new(),
        bank: String::new(),
        allocations: allocations
            .into_iter()
            .map(|(invoice, amount)| Allocation {
                invoice: invoice.into(),
                amount,
            })
            .collect(),
    }
}

#[test]
fn line_amount_applies_quantity_and_discount() {
    // 2.5 × 100.00 = 250.00, less 10 % = 225.00
    assert_eq!(line_amount(&line(2_500, 10_000, 1_000, 2_000)), 22_500);
    // 1/3 of 1.00 rounds half away from zero
    assert_eq!(line_amount(&line(333, 100, 0, 2_000)), 33);
    assert_eq!(line_amount(&line(1_000, 1, 5_000, 2_000)), 1);
}

#[test]
fn totals_group_vat_by_rate() {
    let t = totals(&[
        line(1_000, 10_000, 0, 2_000),
        line(2_000, 5_000, 0, 1_000),
        line(1_000, 333, 0, 2_000),
    ]);
    assert_eq!(t.base, 20_333);
    assert_eq!(t.rates.len(), 2);
    assert_eq!(
        t.rates[0],
        RateTotal {
            vat_bps: 2_000,
            base: 10_333,
            vat: 2_067
        }
    );
    assert_eq!(
        t.rates[1],
        RateTotal {
            vat_bps: 1_000,
            base: 10_000,
            vat: 1_000
        }
    );
    assert_eq!(t.vat, 3_067);
    assert_eq!(t.total, 23_400);
}

#[test]
fn fiscal_label_follows_the_first_month() {
    let d = |s| day(s).unwrap_or(0);
    assert_eq!(fiscal_label(d("2027-03-15"), 1), "2027");
    assert_eq!(fiscal_label(d("2026-09-01"), 9), "2627");
    assert_eq!(fiscal_label(d("2027-08-31"), 9), "2627");
    assert_eq!(fiscal_label(d("2099-12-31"), 7), "9900");
}

#[test]
fn numbers_round_trip_and_follow_on() {
    assert_eq!(format_number(DocKind::Invoice, "2627", 42), "FA-2627-00042");
    assert_eq!(
        parse_number("AV-2027-00003"),
        Some((DocKind::CreditNote, "2027".into(), 3))
    );
    assert_eq!(parse_number("FA-2027"), None);
    assert_eq!(parse_number("XX-2027-00001"), None);
    let issued = [
        ("FA-2627-00001", "2026-09-02"),
        ("FA-2627-00002", "2026-09-05"),
        ("AV-2627-00001", "2026-09-07"),
        ("FA-2526-00009", "2026-06-30"),
    ];
    let (next, last) = next_number(DocKind::Invoice, "2627", issued);
    assert_eq!(next, "FA-2627-00003");
    assert_eq!(last.as_deref(), Some("2026-09-05"));
    let (first, none) = next_number(DocKind::CreditNote, "2728", issued);
    assert_eq!(first, "AV-2728-00001");
    assert_eq!(none, None);
}

#[test]
fn gaps_are_listed_per_series() {
    let gaps = sequence_gaps(["FA-2027-00001", "FA-2027-00004", "AV-2027-00002", "junk"]);
    assert_eq!(gaps, vec!["FA-2027-00002", "FA-2027-00003", "AV-2027-00001"]);
}

#[test]
fn customer_rules() {
    assert_eq!(customer().validate(), Ok(()));
    let mut c = customer();
    c.terms_days = 121;
    assert_eq!(c.validate(), Err("billing.errors.termsTooLong"));
    c.business = false;
    assert_eq!(c.validate(), Ok(()));
    let mut c = customer();
    c.ice = "12345".into();
    assert_eq!(c.validate(), Err("billing.errors.ice"));
    let mut c = customer();
    c.default_vat_bps = 1_400;
    assert_eq!(c.validate(), Err("billing.errors.vatRate"));
    let mut c = customer();
    c.code = "a b".into();
    assert_eq!(c.validate(), Err("billing.errors.customerCode"));
}

#[test]
fn document_rules() {
    let ok = invoice("FA-2027-00001", "2027-01-10", "2027-03-11", "C001", 10_000);
    assert_eq!(ok.validate(), Ok(()));
    let mut d = ok.clone();
    d.lines[0].vat_bps = 1_400;
    assert_eq!(d.validate(), Err("billing.errors.vatRate"));
    let mut d = ok.clone();
    d.lines[0].vat_bps = 0;
    assert_eq!(d.validate(), Err("billing.errors.exemption"));
    d.exemption = "Art. 91-I-F CGI".into();
    assert_eq!(d.validate(), Ok(()));
    let mut d = ok.clone();
    d.due = Some("2027-01-01".into());
    assert_eq!(d.validate(), Err("billing.errors.dueBeforeDate"));
    let mut d = ok.clone();
    d.lines[0].account = "6111".into();
    assert_eq!(d.validate(), Err("billing.errors.account"));
    let mut d = ok.clone();
    d.lines.clear();
    assert_eq!(d.validate(), Err("billing.errors.noLine"));
    let mut d = ok.clone();
    d.kind = DocKind::CreditNote;
    assert_eq!(d.validate(), Err("billing.errors.origin"));
    d.origin = Some("FA-2027-00001".into());
    assert_eq!(d.validate(), Ok(()));
    let mut d = ok;
    d.lines[0].unit_cents = 0;
    assert_eq!(d.validate(), Err("billing.errors.zero"));
}

#[test]
fn open_items_net_credit_notes_and_receipts() {
    let mut credit = doc(
        "a1",
        DocKind::CreditNote,
        Some("AV-2027-00001"),
        "2027-02-01",
        "2027-02-01",
        "C001",
        vec![line(1_000, 2_000, 0, 2_000)],
    );
    credit.origin = Some("FA-2027-00001".into());
    let docs = vec![
        invoice("FA-2027-00002", "2027-01-20", "2027-03-20", "C001", 5_000),
        invoice("FA-2027-00001", "2027-01-10", "2027-03-11", "C001", 10_000),
        doc(
            "d1",
            DocKind::Invoice,
            None,
            "2027-01-30",
            "2027-03-30",
            "C001",
            vec![line(1_000, 99_900, 0, 2_000)],
        ),
        credit,
    ];
    let pays = vec![payment("P1", "C001", 3_000, vec![("FA-2027-00001", 3_000)])];
    let open = open_items(&docs, &pays, None);
    assert_eq!(open.len(), 2, "drafts are not open items");
    assert_eq!(open[0].number, "FA-2027-00001");
    assert_eq!(open[0].total, 12_000);
    assert_eq!(open[0].credited, 2_400);
    assert_eq!(open[0].paid, 3_000);
    assert_eq!(open[0].open, 6_600);
    let without = open_items(&docs, &pays, Some("P1"));
    assert_eq!(without[0].open, 9_600);
}

#[test]
fn receipts_settle_the_oldest_due_first() {
    let docs = vec![
        invoice("FA-2027-00002", "2027-01-20", "2027-03-20", "C001", 5_000),
        invoice("FA-2027-00001", "2027-01-10", "2027-03-11", "C001", 10_000),
    ];
    let open = open_items(&docs, &[], None);
    let a = auto_allocate(15_000, &open);
    assert_eq!(
        a,
        vec![
            Allocation {
                invoice: "FA-2027-00001".into(),
                amount: 12_000
            },
            Allocation {
                invoice: "FA-2027-00002".into(),
                amount: 3_000
            }
        ]
    );
    let all = auto_allocate(50_000, &open);
    assert_eq!(all.iter().map(|x| x.amount).sum::<i64>(), 18_000);
}

#[test]
fn allocations_are_checked_against_open_items() {
    let docs = vec![
        invoice("FA-2027-00001", "2027-01-10", "2027-03-11", "C001", 10_000),
        invoice("FA-2027-00002", "2027-01-10", "2027-03-11", "C002", 10_000),
    ];
    let open = open_items(&docs, &[], None);
    assert_eq!(
        check_allocations(
            &payment("P", "C001", 12_000, vec![("FA-2027-00001", 12_000)]),
            &open
        ),
        Ok(())
    );
    assert_eq!(
        check_allocations(
            &payment("P", "C001", 13_000, vec![("FA-2027-00001", 12_001)]),
            &open
        ),
        Err("billing.errors.allocationOpen")
    );
    assert_eq!(
        check_allocations(
            &payment("P", "C001", 5_000, vec![("FA-2027-00002", 5_000)]),
            &open
        ),
        Err("billing.errors.allocationInvoice")
    );
    assert_eq!(
        check_allocations(
            &payment(
                "P",
                "C001",
                5_000,
                vec![("FA-2027-00001", 1), ("FA-2027-00001", 1)]
            ),
            &open
        ),
        Err("billing.errors.allocation")
    );
    assert_eq!(
        payment("P", "C001", 5_000, vec![("FA-2027-00001", 6_000)]).validate(),
        Err("billing.errors.overAllocated")
    );
}

#[test]
fn ledger_feeds_the_aged_balance() {
    let mut credit = doc(
        "a1",
        DocKind::CreditNote,
        Some("AV-2027-00001"),
        "2027-02-01",
        "2027-02-01",
        "C001",
        vec![line(1_000, 2_000, 0, 2_000)],
    );
    credit.origin = Some("FA-2027-00001".into());
    let docs = vec![
        invoice("FA-2027-00001", "2027-01-10", "2027-02-10", "C001", 10_000),
        credit,
    ];
    let pays = vec![payment("P1", "C001", 12_000, vec![("FA-2027-00001", 9_600)])];
    let entries = ledger_entries(&docs, &pays);
    assert_eq!(entries.len(), 4);
    assert_eq!(
        entries.iter().map(|e| e.amount).sum::<i64>(),
        12_000 - 2_400 - 12_000
    );
    let snap = receivables::age(&entries, day("2027-03-31").unwrap_or(0));
    // invoice fully settled by credit note + allocation; 2 400 advance left
    assert_eq!(snap.len(), 1);
    assert_eq!(snap[0].buckets.iter().sum::<i64>(), 0);
    assert_eq!(snap[0].credit, -2_400);
}

#[test]
fn proposed_entries_balance() {
    let d = doc(
        "x",
        DocKind::Invoice,
        Some("FA-2027-00001"),
        "2027-01-10",
        "2027-03-11",
        "C001",
        vec![line(1_000, 10_000, 0, 2_000), line(1_000, 5_000, 0, 0)],
    );
    let e = document_entry(&d);
    assert_eq!(
        e[0],
        EntryLine {
            account: "3421".into(),
            debit: 17_000,
            credit: 0
        }
    );
    assert_eq!(
        e.iter().map(|l| l.debit).sum::<i64>(),
        e.iter().map(|l| l.credit).sum::<i64>()
    );
    let mut c = d.clone();
    c.kind = DocKind::CreditNote;
    assert_eq!(
        document_entry(&c)[0],
        EntryLine {
            account: "3421".into(),
            debit: 0,
            credit: 17_000
        }
    );
    let p = payment("P1", "C001", 20_000, vec![("FA-2027-00001", 17_000)]);
    let pe = payment_entry(&p);
    assert_eq!(pe.len(), 3);
    assert_eq!(pe[0].account, "5141");
    assert_eq!(
        pe[2],
        EntryLine {
            account: "4421".into(),
            debit: 0,
            credit: 3_000
        }
    );
}

proptest! {
    #[test]
    fn totals_add_up(lines in prop::collection::vec((1i64..10_000_000, 0i64..100_000_000, 0u32..=10_000, prop::sample::select(VAT_RATES.to_vec())), 1..20)) {
        let ls: Vec<DocLine> = lines.into_iter().map(|(q, u, d, v)| line(q, u, d, v)).collect();
        let t = totals(&ls);
        prop_assert_eq!(t.lines.iter().sum::<i64>(), t.base);
        prop_assert_eq!(t.rates.iter().map(|r| r.base).sum::<i64>(), t.base);
        prop_assert_eq!(t.base + t.vat, t.total);
    }

    #[test]
    fn allocation_never_exceeds(amount in 0i64..1_000_000, hts in prop::collection::vec(1i64..100_000, 1..10)) {
        let docs: Vec<Document> = hts.iter().enumerate().map(|(i, h)| invoice(&format_number(DocKind::Invoice, "2027", i as u32 + 1), "2027-01-10", "2027-02-10", "C001", *h)).collect();
        let open = open_items(&docs, &[], None);
        let a = auto_allocate(amount, &open);
        let used: i64 = a.iter().map(|x| x.amount).sum();
        prop_assert!(used <= amount);
        prop_assert_eq!(used, amount.min(open.iter().map(|o| o.open).sum()));
        let p = Payment { allocations: a, ..payment("P", "C001", amount.max(1), vec![]) };
        prop_assert_eq!(check_allocations(&p, &open), Ok(()));
    }
}

#[test]
fn numbers_of_the_accounting_software() {
    assert!(valid_number("F2027/0153"));
    assert!(valid_number("FAC-2027 001"));
    assert!(valid_number("Facture.12_B"));
    assert!(!valid_number(""));
    assert!(!valid_number(" F1"));
    assert!(!valid_number("F<1>"));
    assert!(!valid_number(&"9".repeat(MAX_NUMBER_LEN + 1)));
}
