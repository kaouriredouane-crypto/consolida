//! Customer billing (v2.4.0): customers (`billing_customer`, key
//! `entity|code`), invoices and credit notes (`billing_doc`, key
//! `entity|id`) and receipts (`billing_payment`, key `entity|id`).
//!
//! - Consolida follows the invoices that the accounting software issues
//!   (owner's choice, 14/12/2026): a document is recorded with the number
//!   of that software, or gets an internal number without gap if none is
//!   typed. A draft may be changed or deleted; recording it as issued
//!   freezes it. An issued document is cancelled by a credit note.
//! - Receipts are set against the open invoices of their customer; what is
//!   left is an advance.
//! - The issued documents and the receipts are added to the customer
//!   ledger of the entity (`customer_ledgers`), so the aged balance, the
//!   DSO, the provisions and the reminders count them.
//! - Customer names are shown to the roles that may edit the entity's data
//!   or see the salaries; the others see the codes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::assets;
use crate::billing::{
    self, auto_allocate, check_allocations, due_date, fiscal_label, ledger_entries, next_number, open_items,
    sequence_gaps, valid_number, Customer, DocKind, DocStatus, Document, EntryLine, OpenItem, Payment,
    Totals, MAX_BUSINESS_TERMS,
};
use crate::receivables::Ledger;
use crate::security::permissions::{allowed, Permission, Target};

pub(crate) const CUSTOMERS: &str = "billing_customer";
pub(crate) const DOCUMENTS: &str = "billing_doc";
pub(crate) const PAYMENTS: &str = "billing_payment";
const DAY_MS: i64 = 86_400_000;

fn key(entity: &str, id: &str) -> String {
    format!("{entity}|{id}")
}

fn invalid(k: &str) -> crate::error::AppError {
    err("INVALID_INPUT", k)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BillingRequest {
    pub entity: String,
}

/// A document of the entity, an invoice or a credit note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BillingKey {
    pub entity: String,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CustomerSaveRequest {
    pub customer: Customer,
    /// `true` for a new customer; a code is never renamed.
    pub create: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DocumentSaveRequest {
    /// Saved as a draft; an empty `id` creates one.
    pub document: Document,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PaymentSaveRequest {
    /// An empty `id` creates one.
    pub payment: Payment,
    /// Sets the receipt against the oldest open invoices when it carries
    /// no allocation.
    pub auto_allocate: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DocumentRow {
    pub document: Document,
    pub totals: Totals,
    /// Left to collect on an issued invoice.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub open: Option<i64>,
    /// Entry it would be booked with.
    pub entry: Vec<EntryLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PaymentRow {
    pub payment: Payment,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unallocated: i64,
    pub entry: Vec<EntryLine>,
}

/// Balance of one customer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CustomerRow {
    pub customer: Customer,
    /// Open on its issued invoices.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub open: i64,
    /// Of which past due at today's date.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub overdue: i64,
    /// Receipts not set against an invoice.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub advances: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BillingView {
    pub entity: String,
    pub currency: String,
    pub can_edit: bool,
    pub names_visible: bool,
    /// `YYYY-MM-DD`.
    pub today: String,
    pub fy_start_month: u32,
    pub customers: Vec<CustomerRow>,
    /// Newest first.
    pub documents: Vec<DocumentRow>,
    /// Newest first.
    pub payments: Vec<PaymentRow>,
    /// Issued invoices with something left to collect, oldest due first.
    pub open_items: Vec<OpenItem>,
    /// Numbers missing in a series (should stay empty).
    pub gaps: Vec<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total_open: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total_overdue: i64,
}

/// Hides what identifies a customer.
fn mask(c: &Customer) -> Customer {
    Customer {
        name: c.code.clone(),
        ice: String::new(),
        tax_id: String::new(),
        trade_register: String::new(),
        address: String::new(),
        email: String::new(),
        ..c.clone()
    }
}

fn read_all<T: for<'de> Deserialize<'de>>(rows: Vec<String>) -> Vec<T> {
    rows.iter()
        .filter_map(|j| serde_json::from_str::<T>(j).ok())
        .collect()
}

impl ProjectService {
    pub(crate) fn billing_customers(&self, entity: &str) -> ServiceResult<Vec<Customer>> {
        let mut out: Vec<Customer> = read_all(self.repo.catalog(CUSTOMERS).map_err(store)?);
        out.retain(|c| c.entity == entity);
        out.sort_by(|a, b| a.code.cmp(&b.code));
        Ok(out)
    }

    fn all_documents(&self) -> ServiceResult<Vec<Document>> {
        Ok(read_all(self.repo.catalog(DOCUMENTS).map_err(store)?))
    }

    fn all_payments(&self) -> ServiceResult<Vec<Payment>> {
        Ok(read_all(self.repo.catalog(PAYMENTS).map_err(store)?))
    }

    pub(crate) fn billing_documents(&self, entity: &str) -> ServiceResult<Vec<Document>> {
        let mut out = self.all_documents()?;
        out.retain(|d| d.entity == entity);
        Ok(out)
    }

    pub(crate) fn billing_payments(&self, entity: &str) -> ServiceResult<Vec<Payment>> {
        let mut out = self.all_payments()?;
        out.retain(|p| p.entity == entity);
        Ok(out)
    }

    fn put_json<T: Serialize>(&mut self, kind: &str, k: &str, v: &T) -> ServiceResult<()> {
        let json = serde_json::to_string(v).map_err(|e| err_internal(&e))?;
        self.repo.put_catalog(kind, k, 0, &json).map_err(store)
    }

    /// The imported ledgers, with the issued documents and the receipts of
    /// each entity added (an entity with billing and no import gets a
    /// ledger of its own, batch 0).
    pub(crate) fn customer_ledgers(&self) -> ServiceResult<Vec<Ledger>> {
        let mut by: BTreeMap<String, Ledger> = self
            .ledgers()?
            .into_iter()
            .map(|l| (l.entity.clone(), l))
            .collect();
        let docs = self.all_documents()?;
        let pays = self.all_payments()?;
        let customers: Vec<Customer> = read_all(self.repo.catalog(CUSTOMERS).map_err(store)?);
        let mut entities: Vec<&str> = docs
            .iter()
            .filter(|d| d.status == DocStatus::Issued)
            .map(|d| d.entity.as_str())
            .chain(pays.iter().map(|p| p.entity.as_str()))
            .collect();
        entities.sort_unstable();
        entities.dedup();
        for e in entities {
            let d: Vec<Document> = docs.iter().filter(|d| d.entity == e).cloned().collect();
            let p: Vec<Payment> = pays.iter().filter(|p| p.entity == e).cloned().collect();
            let l = by.entry(e.to_owned()).or_insert_with(|| Ledger {
                entity: e.to_owned(),
                batch: 0,
                names: BTreeMap::new(),
                entries: Vec::new(),
            });
            l.entries.extend(ledger_entries(&d, &p));
            for c in customers.iter().filter(|c| c.entity == e) {
                l.names.entry(c.code.clone()).or_insert_with(|| c.name.clone());
            }
        }
        Ok(by.into_values().collect())
    }

    /// Fiscal first month and currency of an entity.
    fn billing_entity(&self, entity: &str) -> ServiceResult<(u32, String)> {
        self.repo
            .entities()
            .map_err(store)?
            .into_iter()
            .find(|e| e.code == entity)
            .map(|e| (e.fy_start_month, e.currency))
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))
    }

    /// Customers, documents and receipts of an entity.
    pub fn billing(&mut self, req: BillingRequest, now_ms: i64) -> ServiceResult<BillingView> {
        let user = self.require(now_ms, Permission::ViewDashboards, Target::Entity(&req.entity))?;
        let (fy_start_month, currency) = self.billing_entity(&req.entity)?;
        let can_edit = allowed(
            user.role,
            &user.scope,
            Permission::EditData,
            Target::Entity(&req.entity),
        );
        let names_visible = can_edit
            || allowed(
                user.role,
                &user.scope,
                Permission::ViewSalaries,
                Target::Entity(&req.entity),
            );
        let today_day = now_ms.div_euclid(DAY_MS);
        let today = assets::date(today_day);
        let customers = self.billing_customers(&req.entity)?;
        let mut docs = self.billing_documents(&req.entity)?;
        let mut pays = self.billing_payments(&req.entity)?;
        let open = open_items(&docs, &pays, None);
        let open_of: BTreeMap<&str, i64> = open.iter().map(|o| (o.number.as_str(), o.open)).collect();
        let gaps = sequence_gaps(
            docs.iter()
                .filter(|d| d.status == DocStatus::Issued)
                .filter_map(|d| d.number.as_deref()),
        );

        let mut rows: Vec<CustomerRow> = customers
            .iter()
            .map(|c| CustomerRow {
                customer: if names_visible { c.clone() } else { mask(c) },
                open: 0,
                overdue: 0,
                advances: 0,
            })
            .collect();
        for o in &open {
            if let Some(r) = rows.iter_mut().find(|r| r.customer.code == o.customer) {
                r.open += o.open;
                if assets::day(&o.due).is_some_and(|d| d < today_day) {
                    r.overdue += o.open;
                }
            }
        }
        for p in &pays {
            if let Some(r) = rows.iter_mut().find(|r| r.customer.code == p.customer) {
                r.advances += p.unallocated();
            }
        }

        docs.sort_by(|a, b| (&b.date, &b.number, &b.id).cmp(&(&a.date, &a.number, &a.id)));
        pays.sort_by(|a, b| (&b.date, &b.id).cmp(&(&a.date, &a.id)));
        let documents = docs
            .into_iter()
            .map(|d| DocumentRow {
                totals: d.totals(),
                open: (d.status == DocStatus::Issued)
                    .then_some(d.number.as_deref())
                    .flatten()
                    .and_then(|n| open_of.get(n).copied()),
                entry: billing::document_entry(&d),
                document: d,
            })
            .collect();
        let payments = pays
            .into_iter()
            .map(|p| PaymentRow {
                unallocated: p.unallocated(),
                entry: billing::payment_entry(&p),
                payment: p,
            })
            .collect();
        let open_items: Vec<OpenItem> = open.into_iter().filter(|o| o.open != 0).collect();
        let total_open = rows.iter().map(|r| r.open).sum();
        let total_overdue = rows.iter().map(|r| r.overdue).sum();
        Ok(BillingView {
            entity: req.entity,
            currency,
            can_edit,
            names_visible,
            today,
            fy_start_month,
            customers: rows,
            documents,
            payments,
            open_items,
            gaps,
            total_open,
            total_overdue,
        })
    }

    /// Creates or changes a customer.
    pub fn customer_save(&mut self, req: CustomerSaveRequest, now_ms: i64) -> ServiceResult<()> {
        let mut c = req.customer;
        c.entity = c.entity.trim().to_ascii_uppercase();
        c.code = c.code.trim().to_ascii_uppercase();
        for t in [
            &mut c.name,
            &mut c.ice,
            &mut c.tax_id,
            &mut c.trade_register,
            &mut c.address,
            &mut c.email,
        ] {
            *t = t.trim().to_owned();
        }
        self.require(now_ms, Permission::EditData, Target::Entity(&c.entity))?;
        self.billing_entity(&c.entity)?;
        c.validate().map_err(invalid)?;
        let before = self
            .billing_customers(&c.entity)?
            .into_iter()
            .find(|x| x.code == c.code);
        match (req.create, &before) {
            (true, Some(_)) => return Err(err("CONFLICT", "billing.errors.duplicateCustomer")),
            (false, None) => return Err(err("NOT_FOUND", "errors.notFound")),
            _ => {}
        }
        let k = key(&c.entity, &c.code);
        self.put_json(CUSTOMERS, &k, &c)?;
        self.audit(
            now_ms,
            "BILLING_CUSTOMER",
            "customer",
            &k,
            before.as_ref(),
            Some(&c),
        )
    }

    /// Deletes a customer that has no document and no receipt.
    pub fn customer_delete(&mut self, req: BillingKey, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let before = self
            .billing_customers(&req.entity)?
            .into_iter()
            .find(|c| c.code == req.id)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let used = self
            .billing_documents(&req.entity)?
            .iter()
            .any(|d| d.customer == req.id)
            || self
                .billing_payments(&req.entity)?
                .iter()
                .any(|p| p.customer == req.id);
        if used {
            return Err(err("CONFLICT", "billing.errors.customerUsed"));
        }
        let k = key(&req.entity, &req.id);
        self.repo.delete_catalog(CUSTOMERS, &k).map_err(store)?;
        self.audit(
            now_ms,
            "BILLING_CUSTOMER_DELETE",
            "customer",
            &k,
            Some(&before),
            None::<&()>,
        )
    }

    fn active_customer(&self, entity: &str, code: &str) -> ServiceResult<Customer> {
        self.billing_customers(entity)?
            .into_iter()
            .find(|c| c.code == code && c.active)
            .ok_or_else(|| invalid("billing.errors.customer"))
    }

    /// A fresh identifier in a catalog.
    fn fresh_id(&self, kind: &str, prefix: &str, entity: &str, now_ms: i64) -> ServiceResult<String> {
        let taken: Vec<String> = match kind {
            DOCUMENTS => self
                .billing_documents(entity)?
                .into_iter()
                .map(|d| d.id)
                .collect(),
            _ => self.billing_payments(entity)?.into_iter().map(|p| p.id).collect(),
        };
        let mut n = now_ms.max(0);
        loop {
            let id = format!("{prefix}{n:x}");
            if !taken.contains(&id) {
                return Ok(id);
            }
            n += 1;
        }
    }

    /// Creates or changes a draft invoice or credit note.
    pub fn document_save(&mut self, req: DocumentSaveRequest, now_ms: i64) -> ServiceResult<String> {
        let mut d = req.document;
        d.entity = d.entity.trim().to_ascii_uppercase();
        d.customer = d.customer.trim().to_ascii_uppercase();
        d.exemption = d.exemption.trim().to_owned();
        d.note = d.note.trim().to_owned();
        for l in &mut d.lines {
            l.label = l.label.trim().to_owned();
            l.account = l.account.trim().to_owned();
        }
        d.status = DocStatus::Draft;
        // Consolida follows the invoices of the accounting software: the
        // draft keeps the number it issued them under, if typed.
        d.number = d
            .number
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_owned);
        if d.number.as_deref().is_some_and(|n| !valid_number(n)) {
            return Err(invalid("billing.errors.number"));
        }
        self.require(now_ms, Permission::EditData, Target::Entity(&d.entity))?;
        self.billing_entity(&d.entity)?;
        d.validate().map_err(invalid)?;
        self.active_customer(&d.entity, &d.customer)?;
        let docs = self.billing_documents(&d.entity)?;
        if let Some(origin) = &d.origin {
            Self::origin_of(&docs, &d, origin)?;
        }
        let before = if d.id.trim().is_empty() {
            d.id = self.fresh_id(DOCUMENTS, "D", &d.entity, now_ms)?;
            None
        } else {
            let b = docs
                .into_iter()
                .find(|x| x.id == d.id)
                .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
            if b.status == DocStatus::Issued {
                return Err(err("CONFLICT", "billing.errors.issued"));
            }
            if b.kind != d.kind {
                return Err(invalid("billing.errors.kind"));
            }
            Some(b)
        };
        let k = key(&d.entity, &d.id);
        self.put_json(DOCUMENTS, &k, &d)?;
        self.audit(now_ms, "INVOICE", "invoice", &k, before.as_ref(), Some(&d))?;
        Ok(d.id)
    }

    /// The issued invoice a credit note cancels, same customer.
    fn origin_of<'a>(docs: &'a [Document], credit: &Document, origin: &str) -> ServiceResult<&'a Document> {
        docs.iter()
            .find(|x| {
                x.kind == DocKind::Invoice
                    && x.status == DocStatus::Issued
                    && x.number.as_deref() == Some(origin)
                    && x.customer == credit.customer
            })
            .ok_or_else(|| invalid("billing.errors.origin"))
    }

    /// Deletes a draft.
    pub fn document_delete(&mut self, req: BillingKey, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let before = self
            .billing_documents(&req.entity)?
            .into_iter()
            .find(|d| d.id == req.id)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        if before.status == DocStatus::Issued {
            return Err(err("CONFLICT", "billing.errors.issued"));
        }
        let k = key(&req.entity, &req.id);
        self.repo.delete_catalog(DOCUMENTS, &k).map_err(store)?;
        self.audit(
            now_ms,
            "INVOICE_DELETE",
            "invoice",
            &k,
            Some(&before),
            None::<&()>,
        )
    }

    /// Issues a draft: due date, number, then frozen.
    pub fn document_issue(&mut self, req: BillingKey, now_ms: i64) -> ServiceResult<String> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let (fy_start, _) = self.billing_entity(&req.entity)?;
        let docs = self.billing_documents(&req.entity)?;
        let before = docs
            .iter()
            .find(|d| d.id == req.id)
            .cloned()
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        if before.status == DocStatus::Issued {
            return Err(err("CONFLICT", "billing.errors.issued"));
        }
        let mut d = before.clone();
        d.validate().map_err(invalid)?;
        let customer = self.active_customer(&d.entity, &d.customer)?;
        let date = assets::day(&d.date).ok_or_else(|| invalid("billing.errors.date"))?;
        if date > now_ms.div_euclid(DAY_MS) + 1 {
            return Err(invalid("billing.errors.future"));
        }
        let due = d
            .due
            .clone()
            .unwrap_or_else(|| due_date(date, customer.terms_days));
        let due_day = assets::day(&due).ok_or_else(|| invalid("billing.errors.due"))?;
        if d.kind == DocKind::Invoice && customer.business && due_day - date > i64::from(MAX_BUSINESS_TERMS) {
            return Err(invalid("billing.errors.termsTooLong"));
        }
        d.due = Some(due);
        if let (DocKind::CreditNote, Some(origin)) = (d.kind, d.origin.as_deref()) {
            let invoice = Self::origin_of(&docs, &d, origin)?;
            let credited: i64 = docs
                .iter()
                .filter(|x| {
                    x.kind == DocKind::CreditNote
                        && x.status == DocStatus::Issued
                        && x.origin.as_deref() == Some(origin)
                })
                .map(|x| x.totals().total)
                .sum();
            if credited + d.totals().total > invoice.totals().total {
                return Err(invalid("billing.errors.overCredited"));
            }
        }
        let issued = docs.iter().filter(|x| x.status == DocStatus::Issued);
        let number = match d.number.clone() {
            // The number of the accounting software, unique in the entity.
            Some(n) => {
                if issued.clone().any(|x| x.number.as_deref() == Some(n.as_str())) {
                    return Err(err("CONFLICT", "billing.errors.numberUsed"));
                }
                n
            }
            // No number typed: an internal one, without gap.
            None => {
                let label = fiscal_label(date, fy_start);
                let numbers = issued.filter_map(|x| x.number.as_deref().map(|n| (n, x.date.as_str())));
                let (number, last) = next_number(d.kind, &label, numbers);
                if last.as_deref().is_some_and(|l| l > d.date.as_str()) {
                    return Err(invalid("billing.errors.dateBeforeLast"));
                }
                number
            }
        };
        d.status = DocStatus::Issued;
        d.number = Some(number.clone());
        let k = key(&d.entity, &d.id);
        self.put_json(DOCUMENTS, &k, &d)?;
        self.audit(now_ms, "INVOICE_ISSUE", "invoice", &k, Some(&before), Some(&d))?;
        Ok(number)
    }

    /// Creates or changes a receipt.
    pub fn payment_save(&mut self, req: PaymentSaveRequest, now_ms: i64) -> ServiceResult<String> {
        let mut p = req.payment;
        p.entity = p.entity.trim().to_ascii_uppercase();
        p.customer = p.customer.trim().to_ascii_uppercase();
        p.reference = p.reference.trim().to_owned();
        p.bank = p.bank.trim().to_owned();
        self.require(now_ms, Permission::EditData, Target::Entity(&p.entity))?;
        self.billing_entity(&p.entity)?;
        if !p.bank.is_empty() && !(p.bank.starts_with("514") || p.bank.starts_with("516")) {
            return Err(invalid("billing.errors.bank"));
        }
        let pays = self.billing_payments(&p.entity)?;
        let before = if p.id.trim().is_empty() {
            p.id = self.fresh_id(PAYMENTS, "R", &p.entity, now_ms)?;
            None
        } else {
            Some(
                pays.iter()
                    .find(|x| x.id == p.id)
                    .cloned()
                    .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?,
            )
        };
        if before.as_ref().is_some_and(|b| b.customer != p.customer) {
            self.billing_customers(&p.entity)?
                .into_iter()
                .find(|c| c.code == p.customer)
                .ok_or_else(|| invalid("billing.errors.customer"))?;
        } else if before.is_none() {
            self.active_customer(&p.entity, &p.customer)?;
        }
        let docs = self.billing_documents(&p.entity)?;
        let open = open_items(&docs, &pays, Some(&p.id));
        if req.auto_allocate && p.allocations.is_empty() {
            let mine: Vec<OpenItem> = open
                .iter()
                .filter(|o| o.customer == p.customer)
                .cloned()
                .collect();
            p.allocations = auto_allocate(p.amount, &mine);
        }
        p.validate().map_err(invalid)?;
        check_allocations(&p, &open).map_err(invalid)?;
        let k = key(&p.entity, &p.id);
        self.put_json(PAYMENTS, &k, &p)?;
        self.audit(now_ms, "PAYMENT", "payment", &k, before.as_ref(), Some(&p))?;
        Ok(p.id)
    }

    /// Deletes a receipt (its allocations go with it).
    pub fn payment_delete(&mut self, req: BillingKey, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let before = self
            .billing_payments(&req.entity)?
            .into_iter()
            .find(|p| p.id == req.id)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let k = key(&req.entity, &req.id);
        self.repo.delete_catalog(PAYMENTS, &k).map_err(store)?;
        self.audit(
            now_ms,
            "PAYMENT_DELETE",
            "payment",
            &k,
            Some(&before),
            None::<&()>,
        )
    }
}
