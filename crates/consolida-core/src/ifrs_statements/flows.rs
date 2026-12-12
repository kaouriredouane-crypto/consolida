//! Statement of cash flows (IAS 7, v1.9.3), indirect method, built from the
//! consolidated IFRS lines at the opening (closing of the comparative year)
//! and at the closing.
//!
//! - Cash and cash equivalents are the accounts 51 and 59, less the bank
//!   overdrafts (55), repayable on demand (IAS 7 §8).
//! - Every other line of the balance falls into one flow; the flows add up
//!   exactly to the change in cash, whatever the books (a trial balance
//!   that does not balance leaves an "unexplained" line, never absorbed).
//! - The non-cash items of the result (allowances and reversals of the
//!   non-current assets and provisions, share of the equity-accounted
//!   entities, gains on disposal, goodwill amortization) are added back in
//!   the operating flows and taken off the flow of the line they move.
//! - Interest paid (631) and dividends paid are financing flows (IAS 7
//!   §33-34); interest paid is taken equal to the interest expense.
//! - The leases (IFRS 16): a new contract is not a cash flow (IAS 7 §43);
//!   the right-of-use and the lease liability share one flow, the repayment
//!   of the principal, the depreciation of the right-of-use (change of
//!   2838) being added back.
//! - The other comprehensive income (remeasurements, IAS 19) has no cash
//!   effect; the change of the translation reserve is shown as the effect
//!   of exchange rates (IAS 7 §28).

use std::collections::BTreeMap;

use crate::balance::BalanceRowKind;
use crate::statements::StatementLevel;

use super::defs::{self, Line};
use super::{Oci, Row};

/// Where a line of the balance flows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Flow {
    NetResult,
    Inventories,
    Receivables,
    Payables,
    OtherOperating,
    Capex,
    Disposals,
    Financial,
    Capital,
    Equity,
    Borrowings,
    Leases,
    Interest,
    Exchange,
    Cash,
}

/// Non-cash items of the result, added back in the operating flows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Adjustment {
    Depreciation,
    EquityMethod,
    Disposals,
    Finance,
    OtherNonCash,
}

fn flow_of_key(key: &str) -> Flow {
    match key {
        "inventories" => Flow::Inventories,
        "tradeReceivables" => Flow::Receivables,
        "tradePayables" => Flow::Payables,
        "intangibleAssets" | "propertyPlant" | "otherNonCurrentAssets" | defs::GOODWILL => Flow::Capex,
        "financialAssets" | defs::EQUITY_METHOD => Flow::Financial,
        "shareCapital" | "sharePremium" => Flow::Capital,
        "reserves" | defs::NET_INCOME | defs::MINORITY | defs::MINORITY_RESULT => Flow::Equity,
        "borrowings" => Flow::Borrowings,
        "rightOfUse" | "leaseLiabilities" | "currentLeaseLiabilities" => Flow::Leases,
        defs::TRANSLATION => Flow::Exchange,
        "cash" | "bankOverdrafts" => Flow::Cash,
        _ => Flow::OtherOperating,
    }
}

/// Accounts of the non-cash items: prefix, adjustment, flow of the line
/// they move. The longest prefix wins.
const ITEMS: &[(&str, Adjustment, Flow)] = &[
    ("6191", Adjustment::Depreciation, Flow::Capex),
    ("6192", Adjustment::Depreciation, Flow::Capex),
    ("6193", Adjustment::Depreciation, Flow::Capex),
    ("6194", Adjustment::Depreciation, Flow::Capex),
    ("6195", Adjustment::Depreciation, Flow::OtherOperating),
    ("7191", Adjustment::Depreciation, Flow::Capex),
    ("7192", Adjustment::Depreciation, Flow::Capex),
    ("7193", Adjustment::Depreciation, Flow::Capex),
    ("7194", Adjustment::Depreciation, Flow::Capex),
    ("7195", Adjustment::Depreciation, Flow::OtherOperating),
    ("6391", Adjustment::Depreciation, Flow::Borrowings),
    ("6392", Adjustment::Depreciation, Flow::Financial),
    ("6393", Adjustment::Depreciation, Flow::OtherOperating),
    ("7391", Adjustment::Depreciation, Flow::Borrowings),
    ("7392", Adjustment::Depreciation, Flow::Financial),
    ("7393", Adjustment::Depreciation, Flow::OtherOperating),
    ("6591", Adjustment::Depreciation, Flow::Capex),
    ("6592", Adjustment::Depreciation, Flow::Capex),
    ("6593", Adjustment::Depreciation, Flow::Capex),
    ("6594", Adjustment::Depreciation, Flow::OtherOperating),
    ("6595", Adjustment::Depreciation, Flow::OtherOperating),
    ("7591", Adjustment::Depreciation, Flow::Capex),
    ("7592", Adjustment::Depreciation, Flow::Capex),
    ("7593", Adjustment::Depreciation, Flow::Capex),
    ("7594", Adjustment::Depreciation, Flow::OtherOperating),
    ("7595", Adjustment::Depreciation, Flow::OtherOperating),
    ("757", Adjustment::Depreciation, Flow::OtherOperating),
    ("751", Adjustment::Disposals, Flow::Disposals),
    ("651", Adjustment::Disposals, Flow::Capex),
    ("631", Adjustment::Finance, Flow::Interest),
];

/// Accumulated depreciation of the rights-of-use.
const ROU_DEPRECIATION: &str = "2838";

fn item_of(kind: BalanceRowKind, code: &str) -> Option<(Adjustment, Flow)> {
    match kind {
        BalanceRowKind::GoodwillAmortization => Some((Adjustment::Depreciation, Flow::Capex)),
        BalanceRowKind::EquityMethodResult => Some((Adjustment::EquityMethod, Flow::Financial)),
        BalanceRowKind::Account => ITEMS
            .iter()
            .filter(|(p, _, _)| code.starts_with(p))
            .max_by_key(|(p, _, _)| p.len())
            .map(|(_, a, f)| (*a, *f)),
        _ => None,
    }
}

fn is_income(l: &Line) -> bool {
    !l.0.is_sheet(&l.1)
}

/// Debit − credit by flow; the result of the opening (the comparative
/// year, already allocated) is part of the equity.
fn balances(lines: &[Line], opening: bool) -> BTreeMap<Flow, i64> {
    let mut out = BTreeMap::new();
    for l in lines {
        let flow = if is_income(l) {
            if opening || l.0 == BalanceRowKind::MinorityResult {
                Flow::Equity
            } else {
                Flow::NetResult
            }
        } else {
            flow_of_key(defs::row_of(l.0, &l.1, l.2))
        };
        *out.entry(flow).or_default() += l.2;
    }
    out
}

fn rou(lines: &[Line]) -> i64 {
    lines
        .iter()
        .filter(|l| l.0 == BalanceRowKind::Account && l.1.starts_with(ROU_DEPRECIATION))
        .map(|l| l.2)
        .sum()
}

/// The statement of cash flows: `oci` is the other comprehensive income of
/// the period (all shares), `dividends` the dividends paid when entered.
/// The translation differences stay on the exchange line, the minority
/// share included: that of the period (`oci`) and that of the opening
/// (`opening`), which ends in the reserves.
pub fn cash_flows(
    open: &[Line],
    close: &[Line],
    (opening, oci): (Oci, Oci),
    dividends: Option<i64>,
) -> Vec<Row> {
    let (o, c) = (balances(open, true), balances(close, false));
    let get = |m: &BTreeMap<Flow, i64>, f: Flow| m.get(&f).copied().unwrap_or_default();
    // Non-cash items: added back by kind, taken off the line they move.
    let mut added: BTreeMap<Adjustment, i64> = BTreeMap::new();
    let mut moved: BTreeMap<Flow, i64> = BTreeMap::new();
    let mut add = |a: Adjustment, f: Flow, x: i64| {
        *added.entry(a).or_default() += x;
        *moved.entry(f).or_default() += x;
    };
    for l in close.iter().filter(|l| is_income(l)) {
        if let Some((a, f)) = item_of(l.0, &l.1) {
            add(a, f, l.2);
        }
    }
    add(Adjustment::OtherNonCash, Flow::Equity, oci.remeasurements.0);
    let minority = oci.translation.1 - opening.translation.1;
    *moved.entry(Flow::Equity).or_default() += minority;
    *moved.entry(Flow::Exchange).or_default() -= minority;
    // The depreciation of the rights-of-use moves the lease flow.
    let rou = -(rou(close) - rou(open));
    if rou != 0 {
        *moved.entry(Flow::Capex).or_default() -= rou;
        *moved.entry(Flow::Leases).or_default() += rou;
    }
    let flow = |f: Flow| -(get(&c, f) - get(&o, f)) - moved.get(&f).copied().unwrap_or_default();
    let adj = |a: Adjustment| added.get(&a).copied().unwrap_or_default();

    let mut rows = Vec::new();
    let mut push = |key: &'static str, level: StatementLevel, optional: bool, cents: i64| {
        rows.push(Row {
            key,
            level,
            optional,
            cents,
        });
        cents
    };
    use StatementLevel::{Line as L, Section, Subtotal, Total};
    push("operatingSection", Section, false, 0);
    let mut before = push(defs::NET_RESULT, L, false, flow(Flow::NetResult));
    before += push("cfDepreciation", L, false, adj(Adjustment::Depreciation));
    before += push("cfEquityMethod", L, true, adj(Adjustment::EquityMethod));
    before += push("cfDisposalGains", L, true, adj(Adjustment::Disposals));
    before += push("cfFinanceCosts", L, false, adj(Adjustment::Finance));
    before += push("cfOtherNonCash", L, true, adj(Adjustment::OtherNonCash));
    push("cfBeforeWorkingCapital", Subtotal, false, before);
    let mut operating = before;
    operating += push("cfInventories", L, false, flow(Flow::Inventories));
    operating += push("cfReceivables", L, false, flow(Flow::Receivables));
    operating += push("cfPayables", L, false, flow(Flow::Payables));
    operating += push("cfOtherOperating", L, false, flow(Flow::OtherOperating));
    push("cfOperating", Total, false, operating);

    push("investingSection", Section, false, 0);
    let mut investing = push("cfCapex", L, false, flow(Flow::Capex));
    investing += push("cfDisposalProceeds", L, true, flow(Flow::Disposals));
    investing += push("cfFinancialInvestments", L, false, flow(Flow::Financial));
    push("cfInvesting", Total, false, investing);

    push("financingSection", Section, false, 0);
    let mut financing = push("cfCapital", L, true, flow(Flow::Capital));
    let equity = flow(Flow::Equity);
    match dividends {
        Some(d) => {
            financing += push("cfDividends", L, false, -d);
            financing += push("cfOtherEquity", L, false, equity + d);
        }
        None => financing += push("cfDividendsAndOther", L, false, equity),
    }
    financing += push("cfBorrowings", L, false, flow(Flow::Borrowings));
    financing += push("cfLeases", L, true, flow(Flow::Leases));
    financing += push("cfInterestPaid", L, false, flow(Flow::Interest));
    push("cfFinancing", Total, false, financing);

    let exchange = push("cfExchange", L, true, flow(Flow::Exchange));
    let change = operating + investing + financing + exchange;
    push("cfNetChange", Total, false, change);
    let opening = get(&o, Flow::Cash);
    let closing = get(&c, Flow::Cash);
    push("cfOpeningCash", L, false, opening);
    push("cfClosingCash", L, false, closing);
    push("cfUnexplained", L, true, closing - opening - change);
    rows
}

/// The amount of a row of the statement.
pub fn value_of(rows: &[Row], key: &str) -> i64 {
    rows.iter().find(|r| r.key == key).map_or(0, |r| r.cents)
}
