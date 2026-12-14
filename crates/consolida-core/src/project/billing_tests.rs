//! Customer billing through the service (v2.2.0).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    BillingKey, BillingRequest, CustomerSaveRequest, DocumentSaveRequest, PaymentSaveRequest, ProjectService,
    ReceivablesRequest,
};
use crate::billing::{Customer, DocKind, DocLine, DocStatus, Document, Payment, PaymentMode};

/// 2027-03-02: the January documents are in the past.
const T: i64 = 1_798_761_600_000 + 60 * DAY;
const DAY: i64 = 86_400_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn customer(code: &str, business: bool) -> Customer {
    Customer {
        entity: "UA".into(),
        code: code.into(),
        name: format!("Client {code}"),
        business,
        ice: String::new(),
        tax_id: String::new(),
        trade_register: String::new(),
        address: String::new(),
        email: String::new(),
        terms_days: 30,
        default_vat_bps: 2_000,
        active: true,
    }
}

fn draft(customer: &str, date: &str, unit_cents: i64) -> Document {
    Document {
        entity: "UA".into(),
        id: String::new(),
        kind: DocKind::Invoice,
        status: DocStatus::Draft,
        number: None,
        date: date.into(),
        due: None,
        customer: customer.into(),
        lines: vec![DocLine {
            label: "Formation continue".into(),
            qty_milli: 1_000,
            unit_cents,
            discount_bps: 0,
            vat_bps: 2_000,
            account: "7124".into(),
        }],
        origin: None,
        exemption: String::new(),
        note: String::new(),
    }
}

fn receipt(customer: &str, amount: i64) -> Payment {
    Payment {
        entity: "UA".into(),
        id: String::new(),
        date: "2027-01-20".into(),
        customer: customer.into(),
        amount,
        mode: PaymentMode::Transfer,
        reference: "VIR-001".into(),
        bank: String::new(),
        allocations: vec![],
    }
}

fn key(id: &str) -> BillingKey {
    BillingKey {
        entity: "UA".into(),
        id: id.into(),
    }
}

fn view(s: &mut ProjectService) -> super::service::BillingView {
    s.billing(BillingRequest { entity: "UA".into() }, T).unwrap()
}

fn setup() -> ProjectService {
    let mut s = open_demo(T).unwrap();
    for (code, business) in [("B01", true), ("P01", false)] {
        s.customer_save(
            CustomerSaveRequest {
                customer: customer(code, business),
                create: true,
            },
            T,
        )
        .unwrap();
    }
    s
}

fn issue(s: &mut ProjectService, d: Document) -> String {
    let id = s.document_save(DocumentSaveRequest { document: d }, T).unwrap();
    s.document_issue(key(&id), T).unwrap()
}

#[test]
fn customers_are_created_once_and_follow_the_law_on_terms() {
    let mut s = setup();
    let dup = s.customer_save(
        CustomerSaveRequest {
            customer: customer("B01", true),
            create: true,
        },
        T,
    );
    assert!(dup.is_err());
    let mut long = customer("B02", true);
    long.terms_days = 150;
    assert!(s
        .customer_save(
            CustomerSaveRequest {
                customer: long,
                create: true
            },
            T
        )
        .is_err());
    let v = view(&mut s);
    assert_eq!(v.customers.len(), 2);
    assert!(v.can_edit && v.names_visible);
}

#[test]
fn issuing_numbers_without_gap_and_freezes_the_document() {
    let mut s = setup();
    let a = issue(&mut s, draft("B01", "2027-01-05", 100_000));
    let b = issue(&mut s, draft("P01", "2027-01-06", 50_000));
    // UA's fiscal year starts in September in the demo, or January: the
    // label follows the entity.
    assert!(a.starts_with("FA-") && a.ends_with("-00001"), "{a}");
    assert!(b.ends_with("-00002"), "{b}");
    // An earlier date than the last issued document is refused.
    let id = s
        .document_save(
            DocumentSaveRequest {
                document: draft("B01", "2027-01-04", 1_000),
            },
            T,
        )
        .unwrap();
    assert!(s.document_issue(key(&id), T).is_err());
    s.document_delete(key(&id), T).unwrap();
    let v = view(&mut s);
    assert!(v.gaps.is_empty());
    let first = v
        .documents
        .iter()
        .find(|d| d.document.number.as_deref() == Some(a.as_str()))
        .unwrap();
    assert_eq!(first.totals.total, 120_000);
    assert_eq!(first.document.due.as_deref(), Some("2027-02-04"));
    let issued_id = first.document.id.clone();
    // Frozen: no change, no deletion.
    let mut changed = first.document.clone();
    changed.note = "modifiée".into();
    assert!(s
        .document_save(DocumentSaveRequest { document: changed }, T)
        .is_err());
    assert!(s.document_delete(key(&issued_id), T).is_err());
}

#[test]
fn a_business_invoice_due_beyond_120_days_is_refused() {
    let mut s = setup();
    let mut d = draft("B01", "2027-01-05", 1_000);
    d.due = Some("2027-06-30".into());
    let id = s
        .document_save(DocumentSaveRequest { document: d.clone() }, T)
        .unwrap();
    assert!(s.document_issue(key(&id), T).is_err());
    d.customer = "P01".into();
    let id = s.document_save(DocumentSaveRequest { document: d }, T).unwrap();
    assert!(s.document_issue(key(&id), T).is_ok());
}

#[test]
fn credit_notes_never_exceed_their_invoice() {
    let mut s = setup();
    let inv = issue(&mut s, draft("B01", "2027-01-05", 100_000));
    let mut credit = draft("B01", "2027-01-10", 60_000);
    credit.kind = DocKind::CreditNote;
    credit.origin = Some(inv.clone());
    let av = issue(&mut s, credit.clone());
    assert!(av.starts_with("AV-") && av.ends_with("-00001"));
    let id = s
        .document_save(DocumentSaveRequest { document: credit }, T)
        .unwrap();
    assert!(s.document_issue(key(&id), T).is_err());
    let v = view(&mut s);
    let item = v.open_items.iter().find(|o| o.number == inv).unwrap();
    assert_eq!(item.open, 120_000 - 72_000);
}

#[test]
fn receipts_settle_invoices_and_feed_the_aged_balance() {
    let mut s = setup();
    let before = s
        .receivables(
            ReceivablesRequest {
                version: "R2027".into(),
                period: None,
                entity: Some("UA".into()),
            },
            T,
        )
        .unwrap()
        .total
        .total;
    let a = issue(&mut s, draft("B01", "2027-01-05", 100_000));
    let b = issue(&mut s, draft("B01", "2027-01-06", 50_000));
    let id = s
        .payment_save(
            PaymentSaveRequest {
                payment: receipt("B01", 150_000),
                auto_allocate: true,
            },
            T,
        )
        .unwrap();
    let v = view(&mut s);
    let p = v.payments.iter().find(|p| p.payment.id == id).unwrap();
    assert_eq!(p.payment.allocations.len(), 2);
    assert_eq!(p.payment.allocations[0].invoice, a);
    assert_eq!(p.payment.allocations[0].amount, 120_000);
    assert_eq!(p.payment.allocations[1].invoice, b);
    assert_eq!(p.unallocated, 0);
    let row = v.customers.iter().find(|c| c.customer.code == "B01").unwrap();
    assert_eq!(row.open, 30_000);
    // Over-allocation is refused.
    let mut over = receipt("B01", 50_000);
    over.allocations = vec![crate::billing::Allocation {
        invoice: b.clone(),
        amount: 40_000,
    }];
    assert!(s
        .payment_save(
            PaymentSaveRequest {
                payment: over,
                auto_allocate: false
            },
            T
        )
        .is_err());
    // The ledger now carries the billing: the aged balance moves by what
    // is left to collect.
    let after = s
        .receivables(
            ReceivablesRequest {
                version: "R2027".into(),
                period: None,
                entity: Some("UA".into()),
            },
            T,
        )
        .unwrap()
        .total
        .total;
    assert_eq!(after - before, 30_000);
    s.payment_delete(key(&id), T).unwrap();
    assert_eq!(
        view(&mut s)
            .customers
            .iter()
            .find(|c| c.customer.code == "B01")
            .unwrap()
            .open,
        180_000
    );
}

#[test]
fn roles_without_the_right_read_codes_and_cannot_write() {
    let mut s = setup();
    issue(&mut s, draft("B01", "2027-01-05", 100_000));
    let mut d = demo_as("direction");
    let v = d.billing(BillingRequest { entity: "UA".into() }, T).unwrap();
    assert!(!v.can_edit && !v.names_visible);
    assert!(v.customers.iter().all(|c| c.customer.name == c.customer.code));
    assert!(d
        .customer_save(
            CustomerSaveRequest {
                customer: customer("X1", false),
                create: true
            },
            T
        )
        .is_err());
    let mut c = demo_as("ctrl.ua");
    let v = c.billing(BillingRequest { entity: "UA".into() }, T).unwrap();
    assert!(v.can_edit && v.names_visible);
    assert!(c.billing(BillingRequest { entity: "UB".into() }, T).is_err());
}

#[test]
fn the_number_of_the_accounting_software_is_kept_and_unique() {
    let mut s = setup();
    let mut d = draft("B01", "2027-01-05", 100_000);
    d.number = Some("  F2027/0153 ".into());
    let n = issue(&mut s, d);
    assert_eq!(n, "F2027/0153");
    // The same number cannot be recorded twice in the entity.
    let mut again = draft("P01", "2027-01-06", 1_000);
    again.number = Some("F2027/0153".into());
    let id = s
        .document_save(DocumentSaveRequest { document: again }, T)
        .unwrap();
    assert!(s.document_issue(key(&id), T).is_err());
    s.document_delete(key(&id), T).unwrap();
    // A number with forbidden characters is refused at once.
    let mut bad = draft("P01", "2027-01-06", 1_000);
    bad.number = Some("F<1>".into());
    assert!(s.document_save(DocumentSaveRequest { document: bad }, T).is_err());
    // Without a typed number, the internal series still starts at 1, and
    // the software's numbers make no gap.
    let internal = issue(&mut s, draft("P01", "2027-01-07", 1_000));
    assert!(internal.ends_with("-00001"), "{internal}");
    let v = view(&mut s);
    assert!(v.gaps.is_empty());
    let row = v
        .documents
        .iter()
        .find(|r| r.document.number.as_deref() == Some("F2027/0153"))
        .unwrap();
    assert_eq!(row.open, Some(120_000));
}
