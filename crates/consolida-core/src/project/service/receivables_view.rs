//! The customer-account page (v1.8.0): aged balance of the entities of
//! the scope at the closing of an actual version, top debtors, DSO of the
//! invoices, trend over twelve months and reconciliation with the
//! balance (3421 to 3425 for the receivables, 4421 for the credits).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use super::balance_ops::BalanceWarning;
use super::receivables_follow::{DunningRow, FollowEntity, ProvisionView};
use super::receivables_ops::ReceivableSourceKind;
use super::statements_ops::balance_req;
use super::{err, ProjectService, ServiceResult, Target};
use crate::assets;
use crate::consolidation::dataset::parse_period;
use crate::consolidation::fx::{convert, Lookup, Rates};
use crate::receivables::{self, AgedLine, Ledger, BUCKETS};
use crate::security::permissions::{allowed, Permission};
use crate::treasury::RECEIVABLES;
use rust_decimal::Decimal;

/// Customers listed, the largest outstanding first.
pub const MAX_CUSTOMERS: usize = 100;
/// Top debtors whose share of the total is shown.
pub const TOP: usize = 10;
const CREDITS: &str = "4421";
/// Provisions for doubtful receivables in the balance.
const PROVISIONS: &str = "3942";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ReceivablesRequest {
    /// Actual version of the balance reconciled.
    pub version: String,
    /// Closing month; `None`: the last month with a balance sheet.
    pub period: Option<String>,
    /// One entity, or the group.
    pub entity: Option<String>,
}

/// Aged amounts of a scope (entity, customer, total).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ReceivableAmounts {
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub buckets: [i64; BUCKETS],
    /// Open debits (Σ buckets), compared with 3421 to 3425.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub debit: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub credit: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub overdue: i64,
    /// Overdue by more than 90 days.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub over90: i64,
    /// Invoices of the last 365 days (ledger only).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub invoiced: Option<i64>,
    /// DSO of the invoices, tenths of a day.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub dso: Option<i64>,
}

impl ReceivableAmounts {
    fn of(line: &AgedLine, invoiced: Option<i64>) -> Self {
        let debit: i64 = line.buckets.iter().sum();
        Self {
            buckets: line.buckets,
            debit,
            credit: line.credit,
            total: line.total(),
            overdue: line.overdue(),
            over90: line.over_90(),
            invoiced,
            dso: invoiced.and_then(|i| receivables::dso(debit, i)),
        }
    }
    fn add(&mut self, o: &Self) {
        for (a, b) in self.buckets.iter_mut().zip(o.buckets) {
            *a += b;
        }
        self.debit += o.debit;
        self.credit += o.credit;
        self.total += o.total;
        self.overdue += o.overdue;
        self.over90 += o.over90;
        self.invoiced = match (self.invoiced, o.invoiced) {
            (None, None) => None,
            (a, b) => Some(a.unwrap_or(0) + b.unwrap_or(0)),
        };
    }
    fn finish(&mut self) {
        let debit: i64 = self.buckets.iter().sum();
        self.dso = self.invoiced.and_then(|i| receivables::dso(debit, i));
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ReceivableCustomer {
    pub entity: String,
    pub customer: String,
    /// `None` for the roles that do not see the names.
    pub name: Option<String>,
    pub amounts: ReceivableAmounts,
    /// Share of the scope's receivables, basis points.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub share_bps: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ReceivableEntity {
    pub entity: String,
    pub name: String,
    pub currency: String,
    /// Where its figures come from; `None`: no customer data at the date.
    pub source: Option<ReceivableSourceKind>,
    /// Date of the figures (closing, or date of the aged balance).
    pub as_of: Option<String>,
    pub batch: Option<i64>,
    pub customers: u32,
    pub amounts: ReceivableAmounts,
    /// Receivables (3421 to 3425) and credits (4421, positive) in the
    /// balance at the closing.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub balance: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub balance_credit: i64,
    /// Balance − customer data.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gap: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub credit_gap: i64,
    pub can_edit: bool,
    pub names_visible: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ReceivablePoint {
    /// `YYYY-MM`.
    pub period: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub overdue: i64,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub dso: Option<i64>,
    /// Entities with figures at that month end.
    pub entities: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ReceivableSource {
    pub entity: String,
    pub kind: ReceivableSourceKind,
    /// Date of an aged balance; first and last dates of a ledger.
    pub date: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub batch: i64,
    pub lines: u32,
    pub can_edit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ReceivablesView {
    pub version: String,
    pub period: Option<String>,
    pub periods: Vec<String>,
    pub currency: String,
    pub entity: Option<String>,
    pub closing: Option<String>,
    pub total: ReceivableAmounts,
    /// Balance − customer data, summed over the entities (receivables and credits).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gap: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub credit_gap: i64,
    /// Share of the `TOP` largest debtors, basis points.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub top_share_bps: Option<i64>,
    /// Customers with an outstanding amount, and the largest of them.
    pub customer_count: u32,
    pub customers: Vec<ReceivableCustomer>,
    pub entities: Vec<ReceivableEntity>,
    pub trend: Vec<ReceivablePoint>,
    pub sources: Vec<ReceivableSource>,
    /// Proposed provisions against the balance (v1.8.1).
    pub provision: ProvisionView,
    /// Overdue customers and their last reminder (v1.8.1).
    pub dunning: Vec<DunningRow>,
    pub warnings: Vec<BalanceWarning>,
}

/// `YYYY-MM` months up to `period`, `count` of them, oldest first.
fn months(period: &str, count: u32) -> Vec<String> {
    let Some((y, m)) = period.split_once('-') else {
        return Vec::new();
    };
    let (Ok(y), Ok(m)) = (y.parse::<i32>(), m.parse::<i32>()) else {
        return Vec::new();
    };
    let base = y * 12 + m - 1;
    (0..count as i32)
        .rev()
        .map(|k| {
            let i = base - k;
            format!("{:04}-{:02}", i.div_euclid(12), i.rem_euclid(12) + 1)
        })
        .collect()
}

/// What an entity's customer data gives at day `at`.
struct Aged {
    source: ReceivableSourceKind,
    as_of: String,
    batch: i64,
    lines: Vec<(AgedLine, Option<i64>)>,
}

/// An aged line in the group currency, each amount converted on its own
/// at the closing rate (v2.1.0; before, it was added without conversion).
fn converted(line: &AgedLine, rate: Decimal) -> AgedLine {
    AgedLine {
        customer: line.customer.clone(),
        buckets: line.buckets.map(|b| convert(b, rate)),
        credit: convert(line.credit, rate),
    }
}

impl Aged {
    fn at_rate(mut self, rate: Decimal) -> Self {
        if rate != Decimal::ONE {
            for (line, invoiced) in &mut self.lines {
                *line = converted(line, rate);
                *invoiced = invoiced.map(|i| convert(i, rate));
            }
        }
        self
    }
}

fn from_ledger(l: &Ledger, at: i64) -> Aged {
    let sales = receivables::sales(&l.entries, at);
    Aged {
        source: ReceivableSourceKind::Ledger,
        as_of: assets::date(at),
        batch: l.batch,
        lines: receivables::age(&l.entries, at)
            .into_iter()
            .map(|line| {
                let invoiced = sales.get(&line.customer).copied().unwrap_or(0);
                (line, Some(invoiced))
            })
            .collect(),
    }
}

impl ProjectService {
    /// Aged balance, top debtors, DSO and reconciliation with the balance.
    pub fn receivables(&mut self, req: ReceivablesRequest, now_ms: i64) -> ServiceResult<ReceivablesView> {
        let user = self.guard(now_ms, false)?;
        let g = self.gather(&balance_req(&req.version, req.period.clone()), now_ms)?;
        let scope: BTreeSet<String> = g.entities.iter().map(|e| e.code.clone()).collect();
        if req.entity.as_ref().is_some_and(|e| !scope.contains(e)) {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        let picked = |e: &str| scope.contains(e) && req.entity.as_deref().is_none_or(|x| x == e);
        let closing = g.period.as_deref().and_then(assets::month_end);
        let ledgers: HashMap<String, Ledger> = self
            .customer_ledgers()?
            .into_iter()
            .filter(|l| picked(&l.entity))
            .map(|l| (l.entity.clone(), l))
            .collect();
        let snapshots: Vec<_> = self
            .aged_snapshots()?
            .into_iter()
            .filter(|a| picked(&a.entity))
            .collect();
        let right = |p: Permission, e: &str| allowed(user.role, &user.scope, p, Target::Entity(e));
        let mut warnings = g.warnings.clone();
        let settings = self.load_settings()?;
        let rates = Rates::new(&settings.rates);
        let currencies: HashMap<&str, &str> = g
            .entities
            .iter()
            .map(|e| (e.code.as_str(), e.currency.as_str()))
            .collect();
        // Closing rate of an entity's currency for a month; `None`: missing.
        let close = |entity: &str, month: &str| -> Option<Decimal> {
            let from = currencies.get(entity).copied().unwrap_or(g.currency.as_str());
            match rates.lookup(from, &g.currency, "CLOSE", parse_period(month)?) {
                Lookup::Found { rate, .. } => Some(rate),
                Lookup::Missing => None,
            }
        };

        // Figures of one entity at a day, in the group currency: its
        // ledger, else its aged balance of that month (the latest one up to
        // the day); `None` without a closing rate for that month.
        let aged_at = |entity: &str, at: i64| -> Option<Aged> {
            let month = assets::date(at).get(..7).map(str::to_owned)?;
            let rate = close(entity, &month)?;
            if let Some(l) = ledgers.get(entity) {
                return Some(from_ledger(l, at).at_rate(rate));
            }
            snapshots
                .iter()
                .rfind(|a| {
                    a.entity == entity
                        && a.date.starts_with(&month)
                        && assets::day(&a.date).is_some_and(|d| d <= at)
                })
                .map(|a| Aged {
                    source: ReceivableSourceKind::Aged,
                    as_of: a.date.clone(),
                    batch: a.batch,
                    lines: a.lines.iter().map(|l| (l.clone(), None)).collect(),
                })
                .map(|a| a.at_rate(rate))
        };

        let mut balance: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
        let mut booked: BTreeMap<&str, i64> = BTreeMap::new();
        for e in g.entries.iter().filter(|e| picked(&e.entity)) {
            let b = balance.entry(e.entity.as_str()).or_default();
            if RECEIVABLES.iter().any(|c| e.code.starts_with(c)) {
                b.0 += e.cents;
            } else if e.code.starts_with(CREDITS) {
                b.1 -= e.cents;
            } else if e.code.starts_with(PROVISIONS) {
                *booked.entry(e.entity.as_str()).or_default() -= e.cents;
            }
        }

        let mut total = ReceivableAmounts::default();
        let mut customers: Vec<ReceivableCustomer> = Vec::new();
        let mut entities = Vec::new();
        for e in g.entities.iter().filter(|e| picked(&e.code)) {
            let names_visible = right(Permission::ViewSalaries, &e.code);
            let names = ledgers.get(&e.code).map(|l| &l.names);
            let aged = closing.and_then(|c| aged_at(&e.code, c));
            let mut amounts = ReceivableAmounts::default();
            if let Some(a) = &aged {
                let snapshot_names = snapshots
                    .iter()
                    .find(|s| s.entity == e.code && s.date == a.as_of)
                    .map(|s| &s.names);
                for (line, invoiced) in &a.lines {
                    let c = ReceivableAmounts::of(line, *invoiced);
                    amounts.add(&c);
                    let name = names_visible
                        .then(|| {
                            names
                                .or(snapshot_names)
                                .and_then(|n| n.get(&line.customer))
                                .cloned()
                        })
                        .flatten();
                    customers.push(ReceivableCustomer {
                        entity: e.code.clone(),
                        customer: line.customer.clone(),
                        name,
                        amounts: c,
                        share_bps: None,
                    });
                }
                if a.source == ReceivableSourceKind::Aged {
                    amounts.invoiced = None;
                }
                amounts.finish();
            }
            let (bal, bal_credit) = balance.get(e.code.as_str()).copied().unwrap_or((0, 0));
            let debit: i64 = amounts.buckets.iter().sum();
            let has_data = ledgers.contains_key(&e.code) || snapshots.iter().any(|s| s.entity == e.code);
            if e.currency != g.currency && has_data {
                let month = g.period.as_deref().unwrap_or_default();
                let key = if close(&e.code, month).is_some() {
                    "receivablesCurrency"
                } else {
                    "receivablesRateMissing"
                };
                warnings.push(BalanceWarning {
                    key: key.into(),
                    value: e.code.clone(),
                });
            }
            total.add(&amounts);
            entities.push(ReceivableEntity {
                entity: e.code.clone(),
                name: e.name.clone(),
                currency: e.currency.clone(),
                source: aged.as_ref().map(|a| a.source),
                as_of: aged.as_ref().map(|a| a.as_of.clone()),
                batch: aged.as_ref().map(|a| a.batch),
                customers: aged
                    .as_ref()
                    .map_or(0, |a| u32::try_from(a.lines.len()).unwrap_or(u32::MAX)),
                gap: if aged.is_some() { bal - debit } else { 0 },
                credit_gap: if aged.is_some() {
                    bal_credit + amounts.credit
                } else {
                    0
                },
                amounts,
                balance: bal,
                balance_credit: bal_credit,
                can_edit: right(Permission::EditData, &e.code),
                names_visible,
            });
        }
        total.finish();
        let debit_total: i64 = total.buckets.iter().sum();
        customers.sort_by(|a, b| {
            b.amounts
                .total
                .cmp(&a.amounts.total)
                .then_with(|| (&a.entity, &a.customer).cmp(&(&b.entity, &b.customer)))
        });
        let customer_count =
            u32::try_from(customers.iter().filter(|c| c.amounts.total > 0).count()).unwrap_or(0);
        let top: i64 = customers.iter().take(TOP).map(|c| c.amounts.total.max(0)).sum();
        for c in &mut customers {
            c.share_bps = receivables::share_bps(c.amounts.total.max(0), debit_total);
        }
        let follow: Vec<FollowEntity<'_>> = entities
            .iter()
            .map(|e| FollowEntity {
                code: &e.entity,
                name: &e.name,
                has_data: e.source.is_some(),
                booked: booked.get(e.entity.as_str()).copied().unwrap_or(0),
                can_edit: e.can_edit,
            })
            .collect();
        let can_edit_grid = allowed(
            user.role,
            &user.scope,
            Permission::ManageStructure,
            Target::Global,
        );
        let (provision, dunning) = self.follow_up(&follow, &customers, can_edit_grid)?;
        customers.truncate(MAX_CUSTOMERS);

        if entities.iter().all(|e| e.source.is_none()) {
            warnings.push(BalanceWarning {
                key: "noReceivables".into(),
                value: String::new(),
            });
        } else if entities
            .iter()
            .any(|e| e.source.is_some() && (e.gap != 0 || e.credit_gap != 0))
        {
            warnings.push(BalanceWarning {
                key: "receivableGaps".into(),
                value: String::new(),
            });
        }

        let trend = g
            .period
            .as_deref()
            .map(|p| months(p, 12))
            .unwrap_or_default()
            .into_iter()
            .filter_map(|m| {
                let at = assets::month_end(&m)?;
                let mut point = ReceivableAmounts::default();
                let mut count = 0u32;
                for e in entities.iter() {
                    if let Some(a) = aged_at(&e.entity, at) {
                        count += 1;
                        let mut sub = ReceivableAmounts::default();
                        for (line, invoiced) in &a.lines {
                            sub.add(&ReceivableAmounts::of(line, *invoiced));
                        }
                        if a.source == ReceivableSourceKind::Aged {
                            sub.invoiced = None;
                        }
                        point.add(&sub);
                    }
                }
                point.finish();
                Some(ReceivablePoint {
                    period: m,
                    total: point.total,
                    overdue: point.overdue,
                    dso: point.dso,
                    entities: count,
                })
            })
            .collect();

        let mut sources: Vec<ReceivableSource> = ledgers
            .values()
            .map(|l| {
                let dates: BTreeSet<&str> = l.entries.iter().map(|x| x.date.as_str()).collect();
                ReceivableSource {
                    entity: l.entity.clone(),
                    kind: ReceivableSourceKind::Ledger,
                    date: None,
                    from: dates.first().map(|d| (*d).to_owned()),
                    to: dates.last().map(|d| (*d).to_owned()),
                    batch: l.batch,
                    lines: u32::try_from(l.entries.len()).unwrap_or(u32::MAX),
                    can_edit: right(Permission::EditData, &l.entity),
                }
            })
            .collect();
        sources.extend(snapshots.iter().map(|a| ReceivableSource {
            entity: a.entity.clone(),
            kind: ReceivableSourceKind::Aged,
            date: Some(a.date.clone()),
            from: None,
            to: None,
            batch: a.batch,
            lines: u32::try_from(a.lines.len()).unwrap_or(u32::MAX),
            can_edit: right(Permission::EditData, &a.entity),
        }));
        sources.sort_by(|a, b| (&a.entity, &a.date).cmp(&(&b.entity, &b.date)));

        let gap = entities.iter().map(|e| e.gap).sum();
        let credit_gap = entities.iter().map(|e| e.credit_gap).sum();
        Ok(ReceivablesView {
            version: req.version,
            period: g.period.clone(),
            periods: g.periods.clone(),
            currency: g.currency.clone(),
            entity: req.entity,
            closing: closing.map(assets::date),
            top_share_bps: receivables::share_bps(top, debit_total),
            total,
            gap,
            credit_gap,
            customer_count,
            customers,
            entities,
            trend,
            sources,
            provision,
            dunning,
            warnings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::months;

    #[test]
    fn months_cross_the_year() {
        assert_eq!(months("2027-02", 3), vec!["2026-12", "2027-01", "2027-02"]);
        assert!(months("x", 3).is_empty());
    }
}
