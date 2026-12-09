//! Consolidated CGNC statements (v1.5.1): balance sheet (« modèle normal »:
//! gross, depreciation, net for the assets) and income statement (CPC, I to
//! XIII), built from the consolidated balance (after eliminations).
//!
//! - Each account goes to the line of its longest matching prefix
//!   ([`defs`]); an account no line takes is shown on a dedicated
//!   « non classé » line, by its sense, and listed in `unmapped`.
//! - The reciprocity gaps and the translation difference stay on dedicated
//!   lines (CLAUDE.md §6.3): balance-sheet gap in current assets or current
//!   liabilities by its sense, result gap just before the pre-tax result,
//!   translation difference in equity.
//! - The net income of the liabilities is account 119 plus the result of
//!   the CPC, so that total assets = total liabilities when the balance is
//!   balanced.

pub mod contribution;
pub mod defs;
pub mod esg;
pub mod indicators;

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use crate::balance::{side_of, BalanceRowKind, BalanceSide};
use defs::{Def, Sense};

/// One consolidated line of the balance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub kind: BalanceRowKind,
    pub code: String,
    /// Debit − credit, after eliminations.
    pub cents: i64,
}

/// Level of a row of a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum StatementLevel {
    /// Heading, no amount.
    Section,
    Line,
    Subtotal,
    Total,
}

/// One row: amounts as shown (an asset, a liability, a product or a
/// charge is positive). `net = gross − depreciation`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// i18n key under `statements.rows`.
    pub key: &'static str,
    pub level: StatementLevel,
    /// Dedicated line (gap, translation, unclassified): hidden when empty.
    pub optional: bool,
    pub gross: i64,
    pub depreciation: i64,
}

impl Row {
    pub fn net(&self) -> i64 {
        self.gross - self.depreciation
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Statements {
    pub assets: Vec<Row>,
    pub liabilities: Vec<Row>,
    pub income: Vec<Row>,
    /// Account codes no line takes.
    pub unmapped: Vec<String>,
}

/// Keys of the dedicated lines.
pub const NET_INCOME: &str = "netIncome";
pub const SHEET_GAP_ASSETS: &str = "sheetGapAssets";
pub const SHEET_GAP_LIABILITIES: &str = "sheetGapLiabilities";
pub const UNCLASSIFIED_ASSETS: &str = "unclassifiedAssets";
pub const UNCLASSIFIED_LIABILITIES: &str = "unclassifiedLiabilities";
pub const TRANSLATION: &str = "translation";
pub const RESULT_GAP: &str = "resultGap";
pub const UNCLASSIFIED_RESULT: &str = "unclassifiedResult";
/// Dedicated lines of the statutory consolidation (v1.9.0).
pub const GOODWILL: &str = "goodwill";
pub const NEGATIVE_GOODWILL: &str = "negativeGoodwill";
pub const EQUITY_METHOD: &str = "equityMethod";
pub const CONSOLIDATED_RESERVES: &str = "consolidatedReserves";
pub const MINORITY: &str = "minorityInterests";
pub const GOODWILL_AMORTIZATION: &str = "goodwillAmortization";
pub const EQUITY_METHOD_RESULT: &str = "equityMethodResult";
pub const MINORITY_RESULT: &str = "minorityResult";

/// Dedicated lines shown as debits (assets, charges); the others are
/// shown negated (liabilities, products).
const DEBIT_SHOWN: &[&str] = &[
    UNCLASSIFIED_ASSETS,
    SHEET_GAP_ASSETS,
    GOODWILL,
    EQUITY_METHOD,
    GOODWILL_AMORTIZATION,
    MINORITY_RESULT,
];

/// The line of an account and whether it is its depreciation.
fn classify(code: &str) -> Option<(&'static Def, bool)> {
    let mut best: Option<(&'static Def, bool, usize)> = None;
    for group in defs::ALL {
        for d in group.iter() {
            for (prefixes, dep) in [(d.gross, false), (d.depreciation, true)] {
                for p in prefixes {
                    if code.starts_with(p) && best.is_none_or(|(_, _, n)| p.len() > n) {
                        best = Some((d, dep, p.len()));
                    }
                }
            }
        }
    }
    best.map(|(d, dep, _)| (d, dep))
}

/// Key of the row that a consolidated line feeds, `cents` giving the
/// sense of an unclassified balance-sheet account or of a gap.
pub fn row_of(kind: BalanceRowKind, code: &str, cents: i64) -> &'static str {
    match kind {
        BalanceRowKind::Account if code.starts_with(defs::NET_INCOME_PREFIX) => NET_INCOME,
        BalanceRowKind::Account => match classify(code) {
            Some((d, _)) => d.key,
            None if side_of(code) == BalanceSide::Sheet && cents >= 0 => UNCLASSIFIED_ASSETS,
            None if side_of(code) == BalanceSide::Sheet => UNCLASSIFIED_LIABILITIES,
            None => UNCLASSIFIED_RESULT,
        },
        BalanceRowKind::SheetGap if cents >= 0 => SHEET_GAP_ASSETS,
        BalanceRowKind::SheetGap => SHEET_GAP_LIABILITIES,
        BalanceRowKind::ResultGap => RESULT_GAP,
        BalanceRowKind::Unclassified => UNCLASSIFIED_RESULT,
        BalanceRowKind::Translation => TRANSLATION,
        BalanceRowKind::Goodwill => GOODWILL,
        BalanceRowKind::NegativeGoodwill => NEGATIVE_GOODWILL,
        BalanceRowKind::GoodwillDepreciation => GOODWILL,
        BalanceRowKind::EquityMethod => EQUITY_METHOD,
        BalanceRowKind::ConsolidatedReserves => CONSOLIDATED_RESERVES,
        BalanceRowKind::Minority => MINORITY,
        BalanceRowKind::GoodwillAmortization => GOODWILL_AMORTIZATION,
        BalanceRowKind::EquityMethodResult => EQUITY_METHOD_RESULT,
        BalanceRowKind::MinorityResult => MINORITY_RESULT,
    }
}

/// Amounts by key, as shown: (gross, depreciation).
type Amounts = HashMap<&'static str, (i64, i64)>;

fn amounts(items: &[Item]) -> (Amounts, i64, Vec<String>) {
    let mut out: Amounts = HashMap::new();
    let mut unmapped = BTreeSet::new();
    // Result of the period: products − charges = −Σ result-side balances.
    let mut result = 0;
    for it in items {
        if !it.kind.is_sheet(&it.code) {
            result -= it.cents;
        }
        let key = row_of(it.kind, &it.code, it.cents);
        let slot = out.entry(key).or_default();
        match (it.kind, classify(&it.code)) {
            (BalanceRowKind::Account, Some((_, true))) | (BalanceRowKind::GoodwillDepreciation, _) => {
                slot.1 -= it.cents
            }
            (BalanceRowKind::Account, Some((d, false))) => match d.sense {
                Sense::Debit => slot.0 += it.cents,
                Sense::Credit => slot.0 -= it.cents,
            },
            _ => {
                if it.kind == BalanceRowKind::Account && key != NET_INCOME {
                    unmapped.insert(it.code.clone());
                }
                // Assets side lines are debits; every other one is shown
                // negated (a liability, or a contribution to the result).
                if DEBIT_SHOWN.contains(&key) {
                    slot.0 += it.cents;
                } else {
                    slot.0 -= it.cents;
                }
            }
        }
    }
    (out, result, unmapped.into_iter().collect())
}

struct Builder<'a> {
    amounts: &'a Amounts,
    rows: Vec<Row>,
}

impl Builder<'_> {
    fn get(&self, key: &str) -> (i64, i64) {
        self.amounts.get(key).copied().unwrap_or_default()
    }
    fn section(&mut self, key: &'static str) {
        self.push(key, StatementLevel::Section, false, (0, 0));
    }
    fn push(&mut self, key: &'static str, level: StatementLevel, optional: bool, v: (i64, i64)) {
        self.rows.push(Row {
            key,
            level,
            optional,
            gross: v.0,
            depreciation: v.1,
        });
    }
    /// Detail lines; returns their sum.
    fn lines(&mut self, defs: &[Def]) -> (i64, i64) {
        let mut sum = (0, 0);
        for d in defs {
            let v = self.get(d.key);
            sum = (sum.0 + v.0, sum.1 + v.1);
            self.push(d.key, StatementLevel::Line, false, v);
        }
        sum
    }
    fn extra(&mut self, key: &'static str, sum: &mut (i64, i64)) {
        let v = self.get(key);
        *sum = (sum.0 + v.0, sum.1 + v.1);
        self.push(key, StatementLevel::Line, true, v);
    }
}

fn add(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    (a.0 + b.0, a.1 + b.1)
}

fn assets(a: &Amounts, statutory: bool) -> Vec<Row> {
    let mut b = Builder {
        amounts: a,
        rows: Vec::new(),
    };
    b.section("fixedAssets");
    let mut fixed = b.lines(defs::FIXED_ASSETS);
    if statutory {
        b.extra(GOODWILL, &mut fixed);
        b.extra(EQUITY_METHOD, &mut fixed);
    }
    b.push("totalFixedAssets", StatementLevel::Subtotal, false, fixed);
    b.section("currentAssets");
    let mut current = b.lines(defs::CURRENT_ASSETS);
    b.extra(SHEET_GAP_ASSETS, &mut current);
    b.extra(UNCLASSIFIED_ASSETS, &mut current);
    b.push("totalCurrentAssets", StatementLevel::Subtotal, false, current);
    b.section("cashAssetsSection");
    let cash = b.lines(defs::CASH_ASSETS);
    b.push("totalCashAssets", StatementLevel::Subtotal, false, cash);
    b.push(
        "totalAssets",
        StatementLevel::Total,
        false,
        add(add(fixed, current), cash),
    );
    b.rows
}

fn liabilities(a: &Amounts, result: i64, statutory: bool) -> Vec<Row> {
    let mut b = Builder {
        amounts: a,
        rows: Vec::new(),
    };
    b.section("equity");
    let mut equity = b.lines(defs::EQUITY);
    if statutory {
        b.extra(CONSOLIDATED_RESERVES, &mut equity);
    }
    let net = (b.get(NET_INCOME).0 + result, 0);
    equity = add(equity, net);
    b.push(NET_INCOME, StatementLevel::Line, false, net);
    b.extra(TRANSLATION, &mut equity);
    b.push("totalEquity", StatementLevel::Subtotal, false, equity);
    let mut permanent = equity;
    if statutory {
        b.extra(MINORITY, &mut permanent);
        b.extra(NEGATIVE_GOODWILL, &mut permanent);
    }
    let permanent = add(permanent, b.lines(defs::PERMANENT));
    b.push("totalPermanent", StatementLevel::Subtotal, false, permanent);
    b.section("currentLiabilities");
    let mut current = b.lines(defs::CURRENT_LIABILITIES);
    b.extra(SHEET_GAP_LIABILITIES, &mut current);
    b.extra(UNCLASSIFIED_LIABILITIES, &mut current);
    b.push(
        "totalCurrentLiabilities",
        StatementLevel::Subtotal,
        false,
        current,
    );
    b.section("cashLiabilitiesSection");
    let cash = b.lines(defs::CASH_LIABILITIES);
    b.push("totalCashLiabilities", StatementLevel::Subtotal, false, cash);
    let total = add(add(permanent, current), cash);
    b.push("totalLiabilities", StatementLevel::Total, false, total);
    b.rows
}

fn income(a: &Amounts, statutory: bool) -> Vec<Row> {
    let mut b = Builder {
        amounts: a,
        rows: Vec::new(),
    };
    type Part = (&'static str, &'static [Def], &'static str);
    fn block(b: &mut Builder, products: Part, charges: Part, result: &'static str) -> i64 {
        b.section(products.0);
        let p = b.lines(products.1);
        b.push(products.2, StatementLevel::Subtotal, false, p);
        b.section(charges.0);
        let c = b.lines(charges.1);
        b.push(charges.2, StatementLevel::Subtotal, false, c);
        let r = p.0 - c.0;
        b.push(result, StatementLevel::Total, false, (r, 0));
        r
    }
    let operating = block(
        &mut b,
        (
            "operatingProducts",
            defs::OPERATING_PRODUCTS,
            "totalOperatingProducts",
        ),
        (
            "operatingCharges",
            defs::OPERATING_CHARGES,
            "totalOperatingCharges",
        ),
        "operatingResult",
    );
    let financial = block(
        &mut b,
        (
            "financialProducts",
            defs::FINANCIAL_PRODUCTS,
            "totalFinancialProducts",
        ),
        (
            "financialCharges",
            defs::FINANCIAL_CHARGES,
            "totalFinancialCharges",
        ),
        "financialResult",
    );
    let current = operating + financial;
    b.push("currentResult", StatementLevel::Total, false, (current, 0));
    let non_current = block(
        &mut b,
        (
            "nonCurrentProducts",
            defs::NON_CURRENT_PRODUCTS,
            "totalNonCurrentProducts",
        ),
        (
            "nonCurrentCharges",
            defs::NON_CURRENT_CHARGES,
            "totalNonCurrentCharges",
        ),
        "nonCurrentResult",
    );
    let mut others = (0, 0);
    b.extra(RESULT_GAP, &mut others);
    b.extra(UNCLASSIFIED_RESULT, &mut others);
    let pre_tax = current + non_current + others.0;
    b.push("preTaxResult", StatementLevel::Total, false, (pre_tax, 0));
    let tax = b.lines(defs::TAXES);
    let net = pre_tax - tax.0;
    if !statutory {
        b.push("netResult", StatementLevel::Total, false, (net, 0));
        return b.rows;
    }
    b.push("integratedResult", StatementLevel::Total, false, (net, 0));
    let share = b.get(EQUITY_METHOD_RESULT).0;
    let amortization = b.get(GOODWILL_AMORTIZATION).0;
    b.push(EQUITY_METHOD_RESULT, StatementLevel::Line, true, (share, 0));
    b.push(
        GOODWILL_AMORTIZATION,
        StatementLevel::Line,
        true,
        (amortization, 0),
    );
    let whole = net + share - amortization;
    b.push("consolidatedResult", StatementLevel::Total, false, (whole, 0));
    let minority = b.get(MINORITY_RESULT).0;
    b.push(MINORITY_RESULT, StatementLevel::Line, true, (minority, 0));
    b.push("groupResult", StatementLevel::Total, false, (whole - minority, 0));
    b.rows
}

/// Builds the three statements from the consolidated balance.
pub fn build(items: &[Item]) -> Statements {
    build_with(items, false)
}

/// Builds the statements; `statutory` adds the dedicated lines of the
/// statutory consolidation (goodwill, equity method, consolidated
/// reserves, minority interests, group share of the result).
pub fn build_with(items: &[Item], statutory: bool) -> Statements {
    let (a, result, unmapped) = amounts(items);
    Statements {
        assets: assets(&a, statutory),
        liabilities: liabilities(&a, result, statutory),
        income: income(&a, statutory),
        unmapped,
    }
}

#[cfg(test)]
mod tests;
