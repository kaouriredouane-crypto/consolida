//! IAS 1 presentation of the consolidated IFRS statements (v1.9.2): the
//! statement of financial position (non-current, then current) and the
//! statement of profit or loss by nature (IAS 1 §102), built from the
//! consolidated balance after the restatements.
//!
//! Each account goes to the line of its longest matching prefix, so that the
//! restatement accounts (2380, 2838, 3458, 4458, 1488, 4489, 1555) take their own
//! IFRS line before their CGNC class. Amounts are net (an asset, a liability,
//! a product or a charge is positive).

use std::collections::{BTreeSet, HashMap};

use crate::balance::{side_of, BalanceRowKind, BalanceSide};
use crate::statements::defs::NET_INCOME_PREFIX;
use crate::statements::StatementLevel;

use super::Row;

/// How a debit-positive balance is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sense {
    Debit,
    Credit,
}

struct Def {
    key: &'static str,
    sense: Sense,
    prefixes: &'static [&'static str],
}

const fn d(key: &'static str, prefixes: &'static [&'static str]) -> Def {
    Def {
        key,
        sense: Sense::Debit,
        prefixes,
    }
}

const fn c(key: &'static str, prefixes: &'static [&'static str]) -> Def {
    Def {
        key,
        sense: Sense::Credit,
        prefixes,
    }
}

const NON_CURRENT_ASSETS: &[Def] = &[
    d("intangibleAssets", &["22", "282", "292"]),
    d("propertyPlant", &["23", "283", "293"]),
    d("rightOfUse", &["2380", "2838"]),
    d("financialAssets", &["24", "25", "294", "295"]),
    d("deferredTaxAssets", &["3458"]),
    d("otherNonCurrentAssets", &["21", "281", "27"]),
];

const CURRENT_ASSETS: &[Def] = &[
    d("inventories", &["31", "391"]),
    d("tradeReceivables", &["34", "394"]),
    d("otherCurrentAssets", &["35", "395", "37"]),
    d("cash", &["51", "59"]),
];

/// Equity attributable to the owners, without the net income.
const EQUITY: &[Def] = &[
    c("shareCapital", &["111"]),
    c("sharePremium", &["112"]),
    c("reserves", &["113", "114", "115", "116", "117", "118"]),
];

const NON_CURRENT_LIABILITIES: &[Def] = &[
    c("borrowings", &["14"]),
    c("leaseLiabilities", &["1488"]),
    c("employeeBenefits", &["1555"]),
    c("provisions", &["15"]),
    c("deferredTaxLiabilities", &["4458"]),
    c("otherNonCurrentLiabilities", &["13", "17"]),
];

const CURRENT_LIABILITIES: &[Def] = &[
    c("tradePayables", &["44"]),
    c("currentLeaseLiabilities", &["4489"]),
    c("currentProvisions", &["45"]),
    c("otherCurrentLiabilities", &["47"]),
    c("bankOverdrafts", &["55"]),
];

const OPERATING: &[Def] = &[
    c("revenue", &["711", "712"]),
    c("otherOperatingIncome", &["713", "714", "716", "718", "719"]),
    d("purchasesConsumed", &["611", "612"]),
    d("externalExpenses", &["613", "614"]),
    d("taxesDuties", &["616"]),
    d("staffCosts", &["617"]),
    d("otherOperatingExpenses", &["618"]),
    d("depreciationProvisions", &["619"]),
    c("otherIncome", &["75"]),
    d("otherExpenses", &["65"]),
];

const FINANCE: &[Def] = &[c("financeIncome", &["73"]), d("financeCosts", &["63"])];

const TAX: &[Def] = &[d("incomeTax", &["67"])];

const ALL: &[&[Def]] = &[
    NON_CURRENT_ASSETS,
    CURRENT_ASSETS,
    EQUITY,
    NON_CURRENT_LIABILITIES,
    CURRENT_LIABILITIES,
    OPERATING,
    FINANCE,
    TAX,
];

/// Dedicated lines.
pub const GOODWILL: &str = "goodwill";
pub const EQUITY_METHOD: &str = "equityMethodInvestments";
pub const TRANSLATION: &str = "translationReserve";
pub const NET_INCOME: &str = "netIncome";
pub const MINORITY: &str = "nonControllingInterests";
pub const NEGATIVE_GOODWILL: &str = "negativeGoodwill";
pub const SHEET_GAP_ASSETS: &str = "sheetGapAssets";
pub const SHEET_GAP_LIABILITIES: &str = "sheetGapLiabilities";
pub const UNCLASSIFIED_ASSETS: &str = "unclassifiedAssets";
pub const UNCLASSIFIED_LIABILITIES: &str = "unclassifiedLiabilities";
pub const RESULT_GAP: &str = "resultGap";
pub const UNCLASSIFIED_RESULT: &str = "unclassifiedResult";
pub const GOODWILL_AMORTIZATION: &str = "goodwillAmortization";
pub const EQUITY_METHOD_RESULT: &str = "equityMethodResult";
pub const MINORITY_RESULT: &str = "nonControllingResult";

/// Keys of the totals read by the bridge.
pub const TOTAL_ASSETS: &str = "totalAssets";
pub const TOTAL_EQUITY_LIABILITIES: &str = "totalEquityLiabilities";
pub const EQUITY_GROUP: &str = "equityGroup";
pub const TOTAL_EQUITY: &str = "totalEquity";
pub const NET_RESULT: &str = "netResult";
pub const GROUP_RESULT: &str = "groupResult";

/// Dedicated lines shown as debits (assets, charges).
const DEBIT_SHOWN: &[&str] = &[
    GOODWILL,
    EQUITY_METHOD,
    SHEET_GAP_ASSETS,
    UNCLASSIFIED_ASSETS,
    GOODWILL_AMORTIZATION,
    MINORITY_RESULT,
    RESULT_GAP,
    UNCLASSIFIED_RESULT,
];

fn classify(code: &str) -> Option<&'static Def> {
    let mut best: Option<(&'static Def, usize)> = None;
    for group in ALL {
        for def in group.iter() {
            for p in def.prefixes {
                if code.starts_with(p) && best.is_none_or(|(_, n)| p.len() > n) {
                    best = Some((def, p.len()));
                }
            }
        }
    }
    best.map(|(def, _)| def)
}

/// Key of the IFRS line a consolidated line feeds.
pub fn row_of(kind: BalanceRowKind, code: &str, cents: i64) -> &'static str {
    match kind {
        BalanceRowKind::Account if code.starts_with(NET_INCOME_PREFIX) => NET_INCOME,
        BalanceRowKind::Account => match classify(code) {
            Some(def) => def.key,
            None if side_of(code) == BalanceSide::Sheet && cents >= 0 => UNCLASSIFIED_ASSETS,
            None if side_of(code) == BalanceSide::Sheet => UNCLASSIFIED_LIABILITIES,
            None => UNCLASSIFIED_RESULT,
        },
        BalanceRowKind::SheetGap if cents >= 0 => SHEET_GAP_ASSETS,
        BalanceRowKind::SheetGap => SHEET_GAP_LIABILITIES,
        BalanceRowKind::ResultGap => RESULT_GAP,
        BalanceRowKind::Unclassified => UNCLASSIFIED_RESULT,
        BalanceRowKind::Translation => TRANSLATION,
        BalanceRowKind::Goodwill | BalanceRowKind::GoodwillDepreciation => GOODWILL,
        BalanceRowKind::NegativeGoodwill => NEGATIVE_GOODWILL,
        BalanceRowKind::EquityMethod => EQUITY_METHOD,
        BalanceRowKind::ConsolidatedReserves => "reserves",
        BalanceRowKind::Minority => MINORITY,
        BalanceRowKind::GoodwillAmortization => GOODWILL_AMORTIZATION,
        BalanceRowKind::EquityMethodResult => EQUITY_METHOD_RESULT,
        BalanceRowKind::MinorityResult => MINORITY_RESULT,
    }
}

/// One consolidated line: kind, account, debit − credit.
pub type Line = (BalanceRowKind, String, i64);

/// Amounts by key, as shown; the result of the period (products −
/// charges, after the minority share); the unmapped accounts.
pub struct Amounts {
    map: HashMap<&'static str, i64>,
    pub result: i64,
    pub unmapped: Vec<String>,
}

impl Amounts {
    fn get(&self, key: &str) -> i64 {
        self.map.get(key).copied().unwrap_or_default()
    }
}

pub fn amounts(lines: &[Line]) -> Amounts {
    let mut map: HashMap<&'static str, i64> = HashMap::new();
    let mut unmapped = BTreeSet::new();
    let mut result = 0;
    for (kind, code, cents) in lines {
        if !kind.is_sheet(code) {
            result -= cents;
        }
        let key = row_of(*kind, code, *cents);
        let shown = match (kind, classify(code)) {
            (BalanceRowKind::Account, Some(def)) if key != NET_INCOME => match def.sense {
                Sense::Debit => *cents,
                Sense::Credit => -cents,
            },
            _ => {
                if *kind == BalanceRowKind::Account && key != NET_INCOME {
                    unmapped.insert(code.clone());
                }
                if DEBIT_SHOWN.contains(&key) {
                    *cents
                } else {
                    -cents
                }
            }
        };
        *map.entry(key).or_default() += shown;
    }
    Amounts {
        map,
        result,
        unmapped: unmapped.into_iter().collect(),
    }
}

struct Builder<'a> {
    a: &'a Amounts,
    rows: Vec<Row>,
}

impl Builder<'_> {
    fn push(&mut self, key: &'static str, level: StatementLevel, optional: bool, cents: i64) {
        self.rows.push(Row {
            key,
            level,
            optional,
            cents,
        });
    }
    fn section(&mut self, key: &'static str) {
        self.push(key, StatementLevel::Section, false, 0);
    }
    fn lines(&mut self, defs: &[Def]) -> i64 {
        defs.iter()
            .map(|def| {
                let v = self.a.get(def.key);
                self.push(def.key, StatementLevel::Line, false, v);
                v
            })
            .sum()
    }
    /// A dedicated line, hidden by the screen when empty.
    fn extra(&mut self, key: &'static str) -> i64 {
        let v = self.a.get(key);
        self.push(key, StatementLevel::Line, true, v);
        v
    }
    fn total(&mut self, key: &'static str, level: StatementLevel, v: i64) -> i64 {
        self.push(key, level, false, v);
        v
    }
}

pub fn assets(a: &Amounts) -> Vec<Row> {
    let mut b = Builder { a, rows: Vec::new() };
    b.section("nonCurrentAssets");
    let mut non_current = b.extra(GOODWILL);
    non_current += b.lines(NON_CURRENT_ASSETS);
    non_current += b.extra(EQUITY_METHOD);
    b.total("totalNonCurrentAssets", StatementLevel::Subtotal, non_current);
    b.section("currentAssets");
    let mut current = b.lines(CURRENT_ASSETS);
    current += b.extra(SHEET_GAP_ASSETS);
    current += b.extra(UNCLASSIFIED_ASSETS);
    b.total("totalCurrentAssets", StatementLevel::Subtotal, current);
    b.total(TOTAL_ASSETS, StatementLevel::Total, non_current + current);
    b.rows
}

pub fn equity_liabilities(a: &Amounts) -> Vec<Row> {
    let mut b = Builder { a, rows: Vec::new() };
    b.section("equitySection");
    let mut group = b.lines(EQUITY);
    group += b.extra(TRANSLATION);
    let net = a.get(NET_INCOME) + a.result;
    group += net;
    b.push(NET_INCOME, StatementLevel::Line, false, net);
    b.total(EQUITY_GROUP, StatementLevel::Subtotal, group);
    let minority = b.extra(MINORITY);
    let equity = b.total(TOTAL_EQUITY, StatementLevel::Subtotal, group + minority);
    b.section("nonCurrentLiabilities");
    let mut non_current = b.lines(NON_CURRENT_LIABILITIES);
    non_current += b.extra(NEGATIVE_GOODWILL);
    b.total(
        "totalNonCurrentLiabilities",
        StatementLevel::Subtotal,
        non_current,
    );
    b.section("currentLiabilities");
    let mut current = b.lines(CURRENT_LIABILITIES);
    current += b.extra(SHEET_GAP_LIABILITIES);
    current += b.extra(UNCLASSIFIED_LIABILITIES);
    b.total("totalCurrentLiabilities", StatementLevel::Subtotal, current);
    b.total(
        TOTAL_EQUITY_LIABILITIES,
        StatementLevel::Total,
        equity + non_current + current,
    );
    b.rows
}

/// Statement of profit or loss by nature; charges are positive and are
/// subtracted.
pub fn income(a: &Amounts) -> Vec<Row> {
    let mut b = Builder { a, rows: Vec::new() };
    let signed = |defs: &[Def], b: &mut Builder| -> i64 {
        defs.iter()
            .map(|def| {
                let v = b.a.get(def.key);
                b.push(def.key, StatementLevel::Line, false, v);
                if def.sense == Sense::Credit {
                    v
                } else {
                    -v
                }
            })
            .sum()
    };
    let mut operating = signed(OPERATING, &mut b);
    operating -= b.extra(GOODWILL_AMORTIZATION);
    operating -= b.extra(RESULT_GAP);
    operating -= b.extra(UNCLASSIFIED_RESULT);
    b.total("operatingResult", StatementLevel::Total, operating);
    let finance = signed(FINANCE, &mut b);
    b.total("netFinance", StatementLevel::Subtotal, finance);
    let share = b.extra(EQUITY_METHOD_RESULT);
    let pre_tax = b.total("preTaxResult", StatementLevel::Total, operating + finance + share);
    let tax = b.lines(TAX);
    let net = b.total(NET_RESULT, StatementLevel::Total, pre_tax - tax);
    let minority = b.extra(MINORITY_RESULT);
    b.total(GROUP_RESULT, StatementLevel::Total, net - minority);
    b.rows
}
