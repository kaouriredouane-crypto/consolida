//! Cash plan (v1.6.1): the forecast result turned into receipts and
//! payments, month by month or week by week, from the net cash at the
//! last closing.
//!
//! Rules (docs/PLAN.md, 09/12/2026):
//! - sales (711, 712) are collected and purchases (611, 612, 613/614)
//!   paid including VAT, after the customer and supplier delays; a flow is
//!   spread evenly over its month and paid `delay` days later (30-day
//!   months for the shift), so that it may fall on two months;
//! - the opening receivables and payables are settled evenly over the
//!   first `delay` days after the closing;
//! - staff (617), taxes (616), other charges (618, 65), financial charges
//!   (63) and other products (716, 718, 73, 75) are cash in the month;
//!   depreciation, provisions, write-backs, inventory changes, own work,
//!   disposals (651, 751) and the corporate tax (67) are not cash flows:
//!   disposals and the tax are entered by hand;
//! - VAT due = VAT on sales − VAT on purchases of a month, paid the next
//!   month; a credit is carried to the following months;
//! - every split goes through the largest remainder: no cent is created
//!   or lost inside the horizon.

use rust_decimal::Decimal;

use super::{month_days, parse, with_vat};
use crate::money::{allocate_largest_remainder, Money};

/// Days of a month for the shift of the delays, in tenths of a day.
const MONTH: i64 = 300;

/// Operating flows of one month, from the forecast result (cents, signs
/// as amounts: products and charges both positive).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MonthFlows {
    /// 711 + 712, excluding tax.
    pub sales: i64,
    /// 611 + 612 + 613/614 (inventory changes excluded), excluding tax.
    pub purchases: i64,
    /// 617.
    pub staff: i64,
    /// 616.
    pub taxes: i64,
    /// 618 and the cash part of 65.
    pub other_payments: i64,
    /// Cash part of 63.
    pub financial: i64,
    /// 716, 718 and the cash part of 73 and 75.
    pub other_receipts: i64,
}

/// What a result account brings to the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bucket {
    Sales,
    Purchases,
    Staff,
    Taxes,
    OtherPayments,
    Financial,
    OtherReceipts,
}

/// Bucket of a CGNC result account; `None`: not a cash flow.
pub fn bucket(code: &str) -> Option<Bucket> {
    let p = |prefix: &str| code.starts_with(prefix);
    if !p("6") && !p("7") {
        return None;
    }
    let none = [
        "6114", "6124", "619", "639", "651", "659", "67", "713", "714", "719", "739", "751", "757", "759",
    ];
    if none.iter().any(|n| p(n)) {
        return None;
    }
    Some(match code {
        _ if p("711") || p("712") => Bucket::Sales,
        _ if p("611") || p("612") || p("613") || p("614") => Bucket::Purchases,
        _ if p("616") => Bucket::Taxes,
        _ if p("617") => Bucket::Staff,
        _ if p("618") || p("65") => Bucket::OtherPayments,
        _ if p("63") => Bucket::Financial,
        _ if p("71") || p("73") || p("75") => Bucket::OtherReceipts,
        _ => return None,
    })
}

impl MonthFlows {
    /// Adds a result line (debit − credit) of a CGNC account.
    pub fn add(&mut self, code: &str, cents: i64) {
        let charge = cents;
        let product = -cents;
        match bucket(code) {
            Some(Bucket::Sales) => self.sales += product,
            Some(Bucket::Purchases) => self.purchases += charge,
            Some(Bucket::Staff) => self.staff += charge,
            Some(Bucket::Taxes) => self.taxes += charge,
            Some(Bucket::OtherPayments) => self.other_payments += charge,
            Some(Bucket::Financial) => self.financial += charge,
            Some(Bucket::OtherReceipts) => self.other_receipts += product,
            None => {}
        }
    }
}

/// Flows entered by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Manual {
    Investments,
    Disposals,
    LoansIn,
    LoansOut,
    DividendsIn,
    DividendsOut,
    EquityIn,
    /// Signed: + received, − paid.
    PartnerAccounts,
    CorporateTax,
    /// Signed: + refund, − extra payment.
    VatAdjustment,
}

impl Manual {
    pub const ALL: [Manual; 10] = [
        Manual::Investments,
        Manual::Disposals,
        Manual::LoansIn,
        Manual::LoansOut,
        Manual::DividendsIn,
        Manual::DividendsOut,
        Manual::EquityIn,
        Manual::PartnerAccounts,
        Manual::CorporateTax,
        Manual::VatAdjustment,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Manual::Investments => "investments",
            Manual::Disposals => "disposals",
            Manual::LoansIn => "loansIn",
            Manual::LoansOut => "loansOut",
            Manual::DividendsIn => "dividendsIn",
            Manual::DividendsOut => "dividendsOut",
            Manual::EquityIn => "equityIn",
            Manual::PartnerAccounts => "partnerAccounts",
            Manual::CorporateTax => "corporateTax",
            Manual::VatAdjustment => "vatAdjustment",
        }
    }

    pub fn from_key(key: &str) -> Option<Manual> {
        Manual::ALL.into_iter().find(|m| m.key() == key)
    }

    /// The amount is entered with its sign (else positive, the category
    /// giving the direction).
    pub fn signed(self) -> bool {
        matches!(self, Manual::PartnerAccounts | Manual::VatAdjustment)
    }

    /// Cash effect of an entered amount.
    pub fn effect(self, cents: i64) -> i64 {
        match self {
            Manual::Investments | Manual::LoansOut | Manual::DividendsOut | Manual::CorporateTax => -cents,
            _ => cents,
        }
    }
}

/// Lines of the plan, in the order shown.
pub const LINES: [&str; 20] = [
    "customers",
    "otherReceipts",
    "disposals",
    "loansIn",
    "dividendsIn",
    "equityIn",
    "partnerAccounts",
    "suppliers",
    "staff",
    "taxes",
    "otherPayments",
    "financial",
    "vat",
    "corporateTax",
    "investments",
    "budgetedInvestments",
    "loansOut",
    "dividendsOut",
    "netFlow",
    "closingCash",
];

/// Everything one entity brings to the plan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EntityInput {
    pub opening_cash: i64,
    pub opening_receivables: i64,
    pub opening_payables: i64,
    pub vat_bps: i64,
    /// Customer and supplier delays, in tenths of a day.
    pub dso: i64,
    pub dpo: i64,
    /// Net VAT of the closing month, paid in the first month (negative:
    /// credit carried forward).
    pub closing_vat: i64,
    /// One per month of the plan.
    pub months: Vec<MonthFlows>,
    /// (category, month index, amount as entered).
    pub manual: Vec<(Manual, usize, i64)>,
    /// Payments of the budgeted investments: (month index, excluding VAT,
    /// VAT). The VAT is recovered with the return of the next month.
    pub investments: Vec<(usize, i64, i64)>,
}

/// One line of the plan: a cash effect per column (+ in, − out).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub key: &'static str,
    pub values: Vec<i64>,
}

/// The plan of one scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub opening_cash: i64,
    /// Flow lines (customers … dividendsOut), then net flow and closing
    /// cash, in the order of [`LINES`].
    pub lines: Vec<Line>,
}

impl Plan {
    pub fn line(&self, key: &str) -> Option<&Line> {
        self.lines.iter().find(|l| l.key == key)
    }

    /// Columns of the plan.
    pub fn len(&self) -> usize {
        self.lines.first().map_or(0, |l| l.values.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Splits `total` by integer weights with the largest remainder (zero
/// weights: nothing allocated, the total is lost to the caller).
fn split(total: i64, weights: &[i64]) -> Vec<i64> {
    let ws: Vec<Decimal> = weights.iter().map(|w| Decimal::from((*w).max(0))).collect();
    if total == 0 || ws.iter().all(Decimal::is_zero) {
        return vec![0; weights.len()];
    }
    let parts = allocate_largest_remainder(Money::from_cents(total.abs()), &ws)
        .map(|v| v.into_iter().map(Money::cents).collect::<Vec<_>>())
        .unwrap_or_else(|_| vec![0; weights.len()]);
    if total < 0 {
        parts.into_iter().map(|c| -c).collect()
    } else {
        parts
    }
}

/// `amount` paid evenly over `[start, start + len)` (tenths of a day after
/// the start of month 0), on `n` months of 30 days; what falls after the
/// horizon is dropped.
pub fn spread(amount: i64, start: i64, len: i64, n: usize) -> Vec<i64> {
    let mut out = vec![0; n];
    if n == 0 || amount == 0 {
        return out;
    }
    if len <= 0 {
        let month = usize::try_from(start.max(0) / MONTH).unwrap_or(usize::MAX);
        if let Some(v) = out.get_mut(month) {
            *v = amount;
        }
        return out;
    }
    let end = start + len;
    let horizon = MONTH * i64::try_from(n).unwrap_or(i64::MAX / MONTH);
    let mut weights: Vec<i64> = (0..n)
        .map(|j| {
            let j = i64::try_from(j).unwrap_or(0);
            (end.min((j + 1) * MONTH) - start.max(j * MONTH)).max(0)
        })
        .collect();
    weights.push((end - start.max(horizon)).max(0));
    let parts = split(amount, &weights);
    out.copy_from_slice(&parts[..n]);
    out
}

/// Collections (or payments) of the sales (purchases) TTC of each month
/// and of the opening balance, after `delay` tenths of a day.
fn settle(opening: i64, monthly_ttc: &[i64], delay: i64) -> Vec<i64> {
    let n = monthly_ttc.len();
    let delay = delay.max(0);
    let mut out = spread(opening, 0, delay, n);
    for (i, amount) in monthly_ttc.iter().enumerate() {
        let start = i64::try_from(i).unwrap_or(0) * MONTH + delay;
        for (o, v) in out.iter_mut().zip(spread(*amount, start, MONTH, n)) {
            *o += v;
        }
    }
    out
}

/// The monthly plan of one entity.
pub fn entity_plan(input: &EntityInput) -> Plan {
    let n = input.months.len();
    let ttc = |f: fn(&MonthFlows) -> i64| -> Vec<i64> {
        input
            .months
            .iter()
            .map(|m| with_vat(f(m), input.vat_bps))
            .collect()
    };
    let customers = settle(input.opening_receivables, &ttc(|m| m.sales), input.dso);
    let suppliers: Vec<i64> = settle(input.opening_payables, &ttc(|m| m.purchases), input.dpo)
        .into_iter()
        .map(|v| -v)
        .collect();
    // VAT: net of month i paid in month i + 1, credits carried forward.
    let mut vat = vec![0; n];
    let mut carried = 0;
    let mut due_of = |net: i64| {
        let total = net + carried;
        if total > 0 {
            carried = 0;
            total
        } else {
            carried = total;
            0
        }
    };
    if n > 0 {
        vat[0] = -due_of(input.closing_vat);
    }
    let mut deductible = vec![0; n];
    let mut budgeted = vec![0; n];
    for (i, net, tax) in &input.investments {
        if let (Some(d), Some(b)) = (deductible.get_mut(*i), budgeted.get_mut(*i)) {
            *d += tax;
            *b -= net + tax;
        }
    }
    for (i, (v, m)) in vat.iter_mut().skip(1).zip(&input.months).enumerate() {
        let net = with_vat(m.sales, input.vat_bps)
            - m.sales
            - (with_vat(m.purchases, input.vat_bps) - m.purchases)
            - deductible[i];
        *v = -due_of(net);
    }
    let month = |f: fn(&MonthFlows) -> i64, sign: i64| -> Vec<i64> {
        input.months.iter().map(|m| sign * f(m)).collect()
    };
    let manual = |cat: Manual| -> Vec<i64> {
        let mut v = vec![0; n];
        for (c, i, cents) in &input.manual {
            if *c == cat {
                if let Some(x) = v.get_mut(*i) {
                    *x += cat.effect(*cents);
                }
            }
        }
        v
    };
    let adjustment = manual(Manual::VatAdjustment);
    for (v, a) in vat.iter_mut().zip(adjustment) {
        *v += a;
    }
    let flows: Vec<Line> = vec![
        Line {
            key: "customers",
            values: customers,
        },
        Line {
            key: "otherReceipts",
            values: month(|m| m.other_receipts, 1),
        },
        Line {
            key: "disposals",
            values: manual(Manual::Disposals),
        },
        Line {
            key: "loansIn",
            values: manual(Manual::LoansIn),
        },
        Line {
            key: "dividendsIn",
            values: manual(Manual::DividendsIn),
        },
        Line {
            key: "equityIn",
            values: manual(Manual::EquityIn),
        },
        Line {
            key: "partnerAccounts",
            values: manual(Manual::PartnerAccounts),
        },
        Line {
            key: "suppliers",
            values: suppliers,
        },
        Line {
            key: "staff",
            values: month(|m| m.staff, -1),
        },
        Line {
            key: "taxes",
            values: month(|m| m.taxes, -1),
        },
        Line {
            key: "otherPayments",
            values: month(|m| m.other_payments, -1),
        },
        Line {
            key: "financial",
            values: month(|m| m.financial, -1),
        },
        Line {
            key: "vat",
            values: vat,
        },
        Line {
            key: "corporateTax",
            values: manual(Manual::CorporateTax),
        },
        Line {
            key: "investments",
            values: manual(Manual::Investments),
        },
        Line {
            key: "budgetedInvestments",
            values: budgeted,
        },
        Line {
            key: "loansOut",
            values: manual(Manual::LoansOut),
        },
        Line {
            key: "dividendsOut",
            values: manual(Manual::DividendsOut),
        },
    ];
    close(input.opening_cash, flows, n)
}

/// Adds the net flow and the closing cash to flow lines.
fn close(opening_cash: i64, mut flows: Vec<Line>, n: usize) -> Plan {
    let net: Vec<i64> = (0..n).map(|i| flows.iter().map(|l| l.values[i]).sum()).collect();
    let mut cash = opening_cash;
    let closing: Vec<i64> = net
        .iter()
        .map(|v| {
            cash += v;
            cash
        })
        .collect();
    flows.push(Line {
        key: "netFlow",
        values: net,
    });
    flows.push(Line {
        key: "closingCash",
        values: closing,
    });
    Plan {
        opening_cash,
        lines: flows,
    }
}

/// Sum of plans of the same length (the group).
pub fn sum(plans: &[Plan], n: usize) -> Plan {
    let opening: i64 = plans.iter().map(|p| p.opening_cash).sum();
    let flows: Vec<Line> = LINES[..LINES.len() - 2]
        .iter()
        .map(|key| Line {
            key,
            values: (0..n)
                .map(|i| {
                    plans
                        .iter()
                        .filter_map(|p| p.line(key))
                        .map(|l| l.values.get(i).copied().unwrap_or(0))
                        .sum()
                })
                .collect(),
        })
        .collect();
    close(opening, flows, n)
}

/// Calendar months after `closing` (`AAAA-MM`).
pub fn months_after(closing: &str, n: usize) -> Vec<String> {
    let Some((mut y, mut m)) = parse(closing) else {
        return Vec::new();
    };
    (0..n)
        .map(|_| {
            if m == 12 {
                y += 1;
                m = 1;
            } else {
                m += 1;
            }
            format!("{y}-{m:02}")
        })
        .collect()
}

/// One week of a weekly plan: its first and last day (`AAAA-MM-JJ`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Week {
    pub start: String,
    pub end: String,
}

/// Weeks of 7 days from the first day of `months[0]`, with the days of
/// each month that each week covers.
pub fn weeks(months: &[String], count: usize) -> (Vec<Week>, Vec<Vec<i64>>) {
    let mut days: Vec<(String, usize)> = Vec::new(); // (date, month index)
    for (i, p) in months.iter().enumerate() {
        if let Some((y, m)) = parse(p) {
            for d in 1..=month_days(y, m) {
                days.push((format!("{y}-{m:02}-{d:02}"), i));
            }
        }
    }
    let mut list = Vec::new();
    let mut cover = vec![vec![0i64; months.len()]; count];
    for (k, row) in cover.iter_mut().enumerate() {
        let chunk: Vec<&(String, usize)> = days.iter().skip(k * 7).take(7).collect();
        let (Some(first), Some(last)) = (chunk.first(), chunk.last()) else {
            break;
        };
        for (_, i) in &chunk {
            row[*i] += 1;
        }
        list.push(Week {
            start: first.0.clone(),
            end: last.0.clone(),
        });
    }
    cover.truncate(list.len());
    (list, cover)
}

/// A monthly plan spread on weeks: each month's flow evenly over its
/// days (largest remainder); days after the last week are dropped.
pub fn to_weeks(plan: &Plan, months: &[String], cover: &[Vec<i64>]) -> Plan {
    let n = cover.len();
    let mut flows: Vec<Line> = Vec::new();
    for line in plan.lines.iter().take(plan.lines.len().saturating_sub(2)) {
        let mut values = vec![0; n];
        for (i, p) in months.iter().enumerate() {
            let total = line.values.get(i).copied().unwrap_or(0);
            let days = parse(p).map_or(0, |(y, m)| month_days(y, m));
            let mut weights: Vec<i64> = cover.iter().map(|c| c[i]).collect();
            weights.push(days - weights.iter().sum::<i64>());
            for (v, part) in values.iter_mut().zip(split(total, &weights)) {
                *v += part;
            }
        }
        flows.push(Line {
            key: line.key,
            values,
        });
    }
    close(plan.opening_cash, flows, n)
}
