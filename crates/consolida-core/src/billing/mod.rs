//! Customer billing (v2.2.0): the customers of an entity, its invoices and
//! credit notes, and the receipts set against them. The documents issued
//! here feed the customer ledger of the entity, so the aged balance, the
//! DSO, the provisions and the reminders of `receivables` work on them
//! unchanged.
//!
//! Owner's request (12/12/2026): « un module complet pour la gestion
//! client : facturations, paiements, recouvrements, rapprochement
//! bancaire ». Specification: Claude Doc « Cahier des charges : module
//! Clients de Consolida ».
//!
//! Rules taken by default (to be confirmed by the owner):
//! - a draft has no number; the number is given when the document is
//!   issued, per entity, kind and fiscal year, without gap
//!   (`FA-2627-00001`, `AV-2627-00001`); an issued document is never
//!   changed nor deleted, it is cancelled by a credit note;
//! - an issue date may not precede the last issued document of its
//!   series;
//! - VAT rates: 20 %, 10 % and exempt (2026); an exempt line needs the
//!   legal reference of the exemption on the document; VAT is computed per
//!   rate on the document's base, rounded to the cent (half away from
//!   zero);
//! - due date: date + the customer's terms; for a business customer the
//!   terms may not exceed 120 days (law 69-21);
//! - a receipt is set against the customer's invoices, oldest due first,
//!   unless the allocations are given; what is left is an advance (4421);
//! - the credit notes of an invoice may not exceed its amount.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::assets;
use crate::receivables::LedgerEntry;

/// VAT rates allowed on a line, basis points (2026: two rates and exempt).
pub const VAT_RATES: [u32; 3] = [0, 1_000, 2_000];
/// Longest terms of a business customer, days (law 69-21).
pub const MAX_BUSINESS_TERMS: u32 = 120;
/// Terms when none is agreed, days (law 69-21).
pub const DEFAULT_TERMS: u32 = 60;
/// Prefix of the invoice numbers.
pub const INVOICE_PREFIX: &str = "FA";
/// Prefix of the credit-note numbers.
pub const CREDIT_PREFIX: &str = "AV";
/// Digits of the sequence of a number.
const SEQ_DIGITS: usize = 5;
/// Lines of a document.
pub const MAX_LINES: usize = 200;
const MAX_TEXT: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum DocKind {
    Invoice,
    CreditNote,
}

impl DocKind {
    pub fn prefix(self) -> &'static str {
        match self {
            DocKind::Invoice => INVOICE_PREFIX,
            DocKind::CreditNote => CREDIT_PREFIX,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum DocStatus {
    Draft,
    Issued,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum PaymentMode {
    Transfer,
    Cheque,
    Cash,
    /// Bill of exchange (effet), first booked on 3425.
    Bill,
    Card,
}

/// A customer of an entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Customer {
    pub entity: String,
    pub code: String,
    pub name: String,
    /// A company (law 69-21 applies, ICE expected) or a person.
    pub business: bool,
    /// Identifiant commun de l'entreprise (15 digits).
    pub ice: String,
    /// Identifiant fiscal.
    pub tax_id: String,
    /// Registre du commerce.
    pub trade_register: String,
    pub address: String,
    pub email: String,
    pub terms_days: u32,
    /// Rate proposed on a new line, basis points.
    pub default_vat_bps: u32,
    pub active: bool,
}

impl Customer {
    /// `Err(key)`: the i18n key of the first problem.
    pub fn validate(&self) -> Result<(), &'static str> {
        if !valid_code(&self.code) {
            return Err("billing.errors.customerCode");
        }
        if self.name.trim().is_empty() || self.name.len() > MAX_TEXT {
            return Err("billing.errors.customerName");
        }
        if !self.ice.is_empty() && (self.ice.len() != 15 || !self.ice.bytes().all(|b| b.is_ascii_digit())) {
            return Err("billing.errors.ice");
        }
        if self.business && self.terms_days > MAX_BUSINESS_TERMS {
            return Err("billing.errors.termsTooLong");
        }
        if self.terms_days > 3_650 {
            return Err("billing.errors.terms");
        }
        if !VAT_RATES.contains(&self.default_vat_bps) {
            return Err("billing.errors.vatRate");
        }
        let long = [&self.tax_id, &self.trade_register, &self.address, &self.email]
            .iter()
            .any(|t| t.len() > MAX_TEXT);
        if long {
            return Err("billing.errors.tooLong");
        }
        Ok(())
    }
}

/// Codes: 1 to 20 letters, digits, `-`, `_` or `.`.
pub fn valid_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 20
        && code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// Longest number accepted from the accounting software.
pub const MAX_NUMBER_LEN: usize = 40;

/// A document number typed from the accounting software that issued it:
/// 1 to 40 letters, digits, spaces or `- / _ .`, not starting or ending
/// with a space.
pub fn valid_number(number: &str) -> bool {
    !number.is_empty()
        && number.len() <= MAX_NUMBER_LEN
        && number.trim() == number
        && number
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '/' | '_' | '.'))
}

/// One line of an invoice or credit note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DocLine {
    pub label: String,
    /// Quantity, thousandths.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub qty_milli: i64,
    /// Unit price excluding VAT, cents.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unit_cents: i64,
    /// Discount, basis points.
    pub discount_bps: u32,
    pub vat_bps: u32,
    /// Revenue account (class 7).
    pub account: String,
}

/// An invoice or a credit note. Amounts are positive for both kinds; the
/// ledger gives a credit note its sign.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Document {
    pub entity: String,
    /// Internal identifier, kept once issued.
    pub id: String,
    pub kind: DocKind,
    pub status: DocStatus,
    /// Given at issue.
    pub number: Option<String>,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// `YYYY-MM-DD`; `None`: date + the customer's terms, set at issue.
    pub due: Option<String>,
    pub customer: String,
    pub lines: Vec<DocLine>,
    /// Number of the invoice a credit note cancels.
    pub origin: Option<String>,
    /// Legal reference of the exemption, required with an exempt line.
    pub exemption: String,
    pub note: String,
}

/// Base and VAT of one rate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RateTotal {
    pub vat_bps: u32,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub base: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vat: i64,
}

/// Amounts of a document, cents.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Totals {
    /// Excluding VAT, one per line.
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub lines: Vec<i64>,
    pub rates: Vec<RateTotal>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub base: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vat: i64,
    /// Including VAT.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
}

/// `value × num / den`, rounded half away from zero (`den > 0`).
fn scale(value: i128, num: i128, den: i128) -> i64 {
    let p = value * num;
    let q = (p.abs() + den / 2) / den;
    i64::try_from(if p < 0 { -q } else { q }).unwrap_or(i64::MAX)
}

/// Amount excluding VAT of a line: quantity × unit price, less the
/// discount, rounded to the cent.
pub fn line_amount(l: &DocLine) -> i64 {
    let gross = i128::from(l.qty_milli) * i128::from(l.unit_cents);
    scale(
        gross,
        10_000 - i128::from(l.discount_bps.min(10_000)),
        1_000 * 10_000,
    )
}

/// Amounts of a document: lines, then base and VAT per rate.
pub fn totals(lines: &[DocLine]) -> Totals {
    let amounts: Vec<i64> = lines.iter().map(line_amount).collect();
    let mut by: BTreeMap<u32, i64> = BTreeMap::new();
    for (l, a) in lines.iter().zip(&amounts) {
        *by.entry(l.vat_bps).or_default() += a;
    }
    let rates: Vec<RateTotal> = by
        .into_iter()
        .rev()
        .map(|(vat_bps, base)| RateTotal {
            vat_bps,
            base,
            vat: scale(i128::from(base), i128::from(vat_bps), 10_000),
        })
        .collect();
    let base = amounts.iter().sum();
    let vat = rates.iter().map(|r| r.vat).sum();
    Totals {
        lines: amounts,
        rates,
        base,
        vat,
        total: base + vat,
    }
}

impl Document {
    pub fn totals(&self) -> Totals {
        totals(&self.lines)
    }

    /// Checks what can be checked on the document alone (`Err(key)`).
    pub fn validate(&self) -> Result<(), &'static str> {
        let date = assets::day(&self.date).ok_or("billing.errors.date")?;
        if let Some(due) = &self.due {
            let due = assets::day(due).ok_or("billing.errors.due")?;
            if due < date {
                return Err("billing.errors.dueBeforeDate");
            }
        }
        if self.customer.trim().is_empty() {
            return Err("billing.errors.customer");
        }
        if self.lines.is_empty() {
            return Err("billing.errors.noLine");
        }
        if self.lines.len() > MAX_LINES {
            return Err("billing.errors.tooManyLines");
        }
        for l in &self.lines {
            if l.label.trim().is_empty() || l.label.len() > MAX_TEXT {
                return Err("billing.errors.lineLabel");
            }
            if l.qty_milli <= 0 || l.qty_milli > 1_000_000_000_000 {
                return Err("billing.errors.quantity");
            }
            if l.unit_cents < 0 || l.unit_cents > 100_000_000_000_000 {
                return Err("billing.errors.price");
            }
            if l.discount_bps > 10_000 {
                return Err("billing.errors.discount");
            }
            if !VAT_RATES.contains(&l.vat_bps) {
                return Err("billing.errors.vatRate");
            }
            if !l.account.starts_with('7')
                || !l.account.bytes().all(|b| b.is_ascii_digit())
                || l.account.len() > 10
            {
                return Err("billing.errors.account");
            }
        }
        if self.lines.iter().any(|l| l.vat_bps == 0) && self.exemption.trim().is_empty() {
            return Err("billing.errors.exemption");
        }
        if self.exemption.len() > MAX_TEXT || self.note.len() > MAX_TEXT {
            return Err("billing.errors.tooLong");
        }
        if self.totals().total <= 0 {
            return Err("billing.errors.zero");
        }
        match (self.kind, &self.origin) {
            (DocKind::CreditNote, None) => Err("billing.errors.origin"),
            (DocKind::Invoice, Some(_)) => Err("billing.errors.origin"),
            _ => Ok(()),
        }
    }
}

/// Label of the fiscal year a day belongs to: `2027` for a calendar year,
/// `2627` for a year from July 2026 to June 2027.
pub fn fiscal_label(day: i64, fy_start_month: u32) -> String {
    let d = assets::date(day);
    let y: i32 = d.get(..4).and_then(|s| s.parse().ok()).unwrap_or(0);
    let m: u32 = d.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(1);
    let start = fy_start_month.clamp(1, 12);
    if start == 1 {
        return format!("{y:04}");
    }
    let first = if m >= start { y } else { y - 1 };
    format!("{:02}{:02}", first.rem_euclid(100), (first + 1).rem_euclid(100))
}

/// `FA-2627-00042`.
pub fn format_number(kind: DocKind, label: &str, seq: u32) -> String {
    format!("{}-{label}-{seq:0width$}", kind.prefix(), width = SEQ_DIGITS)
}

/// (kind, fiscal label, sequence) of a number made by `format_number`.
pub fn parse_number(number: &str) -> Option<(DocKind, String, u32)> {
    let mut parts = number.split('-');
    let kind = match parts.next()? {
        INVOICE_PREFIX => DocKind::Invoice,
        CREDIT_PREFIX => DocKind::CreditNote,
        _ => return None,
    };
    let label = parts.next()?.to_owned();
    let seq = parts.next()?.parse().ok()?;
    parts.next().is_none().then_some((kind, label, seq))
}

/// Next number of a series, given the numbers already issued in it, and
/// the earliest date the next document may bear.
pub fn next_number<'a>(
    kind: DocKind,
    label: &str,
    issued: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> (String, Option<String>) {
    let mut last: Option<(u32, String)> = None;
    for (number, date) in issued {
        if let Some((k, l, seq)) = parse_number(number) {
            if k == kind && l == label && last.as_ref().is_none_or(|(s, _)| seq > *s) {
                last = Some((seq, date.to_owned()));
            }
        }
    }
    let seq = last.as_ref().map_or(1, |(s, _)| s + 1);
    (format_number(kind, label, seq), last.map(|(_, d)| d))
}

/// Missing numbers of each series (kind, label): sequences between 1 and
/// the highest one that were never issued.
pub fn sequence_gaps<'a>(numbers: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut series: BTreeMap<(DocKind, String), Vec<u32>> = BTreeMap::new();
    for n in numbers {
        if let Some((k, l, s)) = parse_number(n) {
            series.entry((k, l)).or_default().push(s);
        }
    }
    let mut out = Vec::new();
    for ((k, l), mut seqs) in series {
        seqs.sort_unstable();
        seqs.dedup();
        let mut expected = 1;
        for s in seqs {
            while expected < s {
                out.push(format_number(k, &l, expected));
                expected += 1;
            }
            expected = s + 1;
        }
    }
    out
}

/// Due date of a document dated `date` for a customer with these terms.
pub fn due_date(date: i64, terms_days: u32) -> String {
    assets::date(date + i64::from(terms_days))
}

/// Part of a receipt set against an invoice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Allocation {
    /// Number of the invoice.
    pub invoice: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub amount: i64,
}

/// A receipt from a customer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Payment {
    pub entity: String,
    pub id: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    pub customer: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub amount: i64,
    pub mode: PaymentMode,
    /// Transfer reference, cheque number…
    pub reference: String,
    /// Bank account (5141…) it was paid into.
    pub bank: String,
    pub allocations: Vec<Allocation>,
}

impl Payment {
    pub fn allocated(&self) -> i64 {
        self.allocations.iter().map(|a| a.amount).sum()
    }
    /// What is not set against an invoice: an advance (4421).
    pub fn unallocated(&self) -> i64 {
        self.amount - self.allocated()
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        assets::day(&self.date).ok_or("billing.errors.date")?;
        if self.customer.trim().is_empty() {
            return Err("billing.errors.customer");
        }
        if self.amount <= 0 || self.amount > 100_000_000_000_000 {
            return Err("billing.errors.amount");
        }
        if self.allocations.iter().any(|a| a.amount <= 0) {
            return Err("billing.errors.allocation");
        }
        if self.allocated() > self.amount {
            return Err("billing.errors.overAllocated");
        }
        if self.reference.len() > MAX_TEXT || self.bank.len() > 40 {
            return Err("billing.errors.tooLong");
        }
        Ok(())
    }
}

/// An issued invoice and what is left to collect on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct OpenItem {
    pub number: String,
    pub customer: String,
    pub date: String,
    pub due: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
    /// Issued credit notes on it.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub credited: i64,
    /// Receipts set against it.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub paid: i64,
    /// total − credited − paid (< 0: the customer is owed).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub open: i64,
}

/// Open items of the issued invoices of `docs`, `skip` being a receipt
/// left out (the one being edited).
pub fn open_items(docs: &[Document], payments: &[Payment], skip: Option<&str>) -> Vec<OpenItem> {
    let mut items: BTreeMap<&str, OpenItem> = BTreeMap::new();
    for d in docs
        .iter()
        .filter(|d| d.status == DocStatus::Issued && d.kind == DocKind::Invoice)
    {
        if let Some(n) = &d.number {
            let total = d.totals().total;
            items.insert(
                n,
                OpenItem {
                    number: n.clone(),
                    customer: d.customer.clone(),
                    date: d.date.clone(),
                    due: d.due.clone().unwrap_or_else(|| d.date.clone()),
                    total,
                    credited: 0,
                    paid: 0,
                    open: total,
                },
            );
        }
    }
    for d in docs
        .iter()
        .filter(|d| d.status == DocStatus::Issued && d.kind == DocKind::CreditNote)
    {
        if let Some(item) = d.origin.as_deref().and_then(|o| items.get_mut(o)) {
            let t = d.totals().total;
            item.credited += t;
            item.open -= t;
        }
    }
    for p in payments.iter().filter(|p| Some(p.id.as_str()) != skip) {
        for a in &p.allocations {
            if let Some(item) = items.get_mut(a.invoice.as_str()) {
                item.paid += a.amount;
                item.open -= a.amount;
            }
        }
    }
    let mut out: Vec<OpenItem> = items.into_values().collect();
    out.sort_by(|a, b| (&a.due, &a.date, &a.number).cmp(&(&b.due, &b.date, &b.number)));
    out
}

/// Sets `amount` against the open invoices of a customer (already in
/// order, oldest due first).
pub fn auto_allocate(amount: i64, open: &[OpenItem]) -> Vec<Allocation> {
    let mut left = amount.max(0);
    let mut out = Vec::new();
    for item in open.iter().filter(|i| i.open > 0) {
        if left == 0 {
            break;
        }
        let used = item.open.min(left);
        out.push(Allocation {
            invoice: item.number.clone(),
            amount: used,
        });
        left -= used;
    }
    out
}

/// Checks the allocations of a receipt against the open items of its
/// customer, computed without the receipt itself.
pub fn check_allocations(p: &Payment, open: &[OpenItem]) -> Result<(), &'static str> {
    let mut seen = std::collections::BTreeSet::new();
    for a in &p.allocations {
        if !seen.insert(a.invoice.as_str()) {
            return Err("billing.errors.allocation");
        }
        let item = open
            .iter()
            .find(|i| i.number == a.invoice && i.customer == p.customer)
            .ok_or("billing.errors.allocationInvoice")?;
        if a.amount > item.open {
            return Err("billing.errors.allocationOpen");
        }
    }
    Ok(())
}

/// Ledger lines of the issued documents and of the receipts: an invoice is
/// a debit lettered with its number; a credit note and each allocation are
/// credits lettered with the invoice they settle; what a receipt leaves
/// unallocated is a credit without letter.
pub fn ledger_entries(docs: &[Document], payments: &[Payment]) -> Vec<LedgerEntry> {
    let mut out = Vec::new();
    for d in docs.iter().filter(|d| d.status == DocStatus::Issued) {
        let Some(number) = &d.number else { continue };
        let total = d.totals().total;
        let (amount, letter) = match d.kind {
            DocKind::Invoice => (total, number.clone()),
            DocKind::CreditNote => (-total, d.origin.clone().unwrap_or_default()),
        };
        out.push(LedgerEntry {
            customer: d.customer.clone(),
            piece: number.clone(),
            date: d.date.clone(),
            due: d.due.clone(),
            amount,
            letter: Some(letter),
            row: 0,
        });
    }
    for p in payments {
        let piece = if p.reference.trim().is_empty() {
            p.id.clone()
        } else {
            p.reference.clone()
        };
        for a in &p.allocations {
            out.push(LedgerEntry {
                customer: p.customer.clone(),
                piece: piece.clone(),
                date: p.date.clone(),
                due: None,
                amount: -a.amount,
                letter: Some(a.invoice.clone()),
                row: 0,
            });
        }
        if p.unallocated() > 0 {
            out.push(LedgerEntry {
                customer: p.customer.clone(),
                piece,
                date: p.date.clone(),
                due: None,
                amount: -p.unallocated(),
                letter: None,
                row: 0,
            });
        }
    }
    out
}

/// One line of a proposed journal entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct EntryLine {
    pub account: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub debit: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub credit: i64,
}

/// Collective account of the customers (CGNC).
pub const CUSTOMERS_ACCOUNT: &str = "3421";
/// VAT invoiced (CGNC).
pub const VAT_ACCOUNT: &str = "4455";
/// Customer advances (CGNC).
pub const ADVANCES_ACCOUNT: &str = "4421";
/// Bills receivable (CGNC).
pub const BILLS_ACCOUNT: &str = "3425";
/// Bank and cash (CGNC), when a receipt names no account.
pub const BANK_ACCOUNT: &str = "5141";
pub const CASH_ACCOUNT: &str = "5161";

/// The entry a document would be booked with (never booked by Consolida):
/// customers against revenue and VAT, reversed for a credit note. Debits
/// equal credits.
pub fn document_entry(d: &Document) -> Vec<EntryLine> {
    let t = d.totals();
    let mut revenue: BTreeMap<&str, i64> = BTreeMap::new();
    for (l, a) in d.lines.iter().zip(&t.lines) {
        *revenue.entry(l.account.as_str()).or_default() += a;
    }
    let mut lines = vec![EntryLine {
        account: CUSTOMERS_ACCOUNT.to_owned(),
        debit: t.total,
        credit: 0,
    }];
    lines.extend(revenue.into_iter().map(|(account, a)| EntryLine {
        account: account.to_owned(),
        debit: 0,
        credit: a,
    }));
    if t.vat != 0 {
        lines.push(EntryLine {
            account: VAT_ACCOUNT.to_owned(),
            debit: 0,
            credit: t.vat,
        });
    }
    if d.kind == DocKind::CreditNote {
        for l in &mut lines {
            std::mem::swap(&mut l.debit, &mut l.credit);
        }
    }
    lines
}

/// The entry of a receipt: bank (cash, bills) against the customers for
/// what is allocated and the advances for the rest.
pub fn payment_entry(p: &Payment) -> Vec<EntryLine> {
    let debit_account = match p.mode {
        PaymentMode::Bill => BILLS_ACCOUNT.to_owned(),
        PaymentMode::Cash => CASH_ACCOUNT.to_owned(),
        _ if p.bank.trim().is_empty() => BANK_ACCOUNT.to_owned(),
        _ => p.bank.trim().to_owned(),
    };
    let mut lines = vec![EntryLine {
        account: debit_account,
        debit: p.amount,
        credit: 0,
    }];
    if p.allocated() > 0 {
        lines.push(EntryLine {
            account: CUSTOMERS_ACCOUNT.to_owned(),
            debit: 0,
            credit: p.allocated(),
        });
    }
    if p.unallocated() > 0 {
        lines.push(EntryLine {
            account: ADVANCES_ACCOUNT.to_owned(),
            debit: 0,
            credit: p.unallocated(),
        });
    }
    lines
}

#[cfg(test)]
mod tests;
