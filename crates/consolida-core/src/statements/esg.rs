//! État des soldes de gestion (ESG, CGNC « modèle normal », v1.5.2):
//! tableau de formation des résultats (TFR) and self-financing capacity
//! (CAF, additive method), built from the statements and the consolidated
//! lines.
//!
//! - TFR: the CPC rearranged; its net result equals the CPC's, the
//!   reciprocity gap and unclassified accounts staying on their own line.
//! - CAF: net result + allowances − reversals of the fixed assets and
//!   long-term provisions (the current assets and cash excluded, CGNC
//!   note (1) and (2)), − disposal proceeds (751) + net value of the
//!   assets disposed (651); the reversals of investment grants (757) are
//!   deducted (note (3)). Dividends paid are not in a trial balance: the
//!   self-financing after distribution is not shown.

use super::{Item, Row, StatementLevel, Statements, RESULT_GAP, UNCLASSIFIED_RESULT};
use crate::balance::BalanceRowKind;

/// One figure of the ESG: i18n key under `dashboard.esg`, amount as shown
/// (a product, a charge or a margin; a negative margin is a loss).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Figure {
    pub key: &'static str,
    pub level: StatementLevel,
    pub value: i64,
}

fn net(rows: &[Row], key: &str) -> i64 {
    rows.iter().find(|r| r.key == key).map_or(0, Row::net)
}

fn line(key: &'static str, value: i64) -> Figure {
    Figure {
        key,
        level: StatementLevel::Line,
        value,
    }
}

fn total(key: &'static str, value: i64) -> Figure {
    Figure {
        key,
        level: StatementLevel::Total,
        value,
    }
}

/// Revenue (chiffre d'affaires): sales of goods and of goods and services
/// produced (711 + 712).
pub fn revenue(s: &Statements) -> i64 {
    net(&s.income, "salesGoods") + net(&s.income, "salesServices")
}

/// Tableau de formation des résultats (I to X).
pub fn tfr(s: &Statements) -> Vec<Figure> {
    let i = &s.income;
    let v = |k: &str| net(i, k);
    let margin = v("salesGoods") - v("purchasesGoods");
    let production = v("salesServices") + v("stockChange") + v("ownWork");
    let consumption = v("purchasesMaterials") + v("externalCharges");
    let value_added = margin + production - consumption;
    let ebitda = value_added + v("operatingGrants") - v("taxes") - v("staff");
    let operating = ebitda + v("otherOperatingProducts") - v("otherOperatingCharges")
        + v("operatingReversals")
        - v("operatingAllowances");
    let current = operating + v("financialResult");
    let others = v(RESULT_GAP) + v(UNCLASSIFIED_RESULT);
    let result = current + v("nonCurrentResult") + others - v("incomeTax");
    vec![
        line("salesGoods", v("salesGoods")),
        line("purchasesGoods", v("purchasesGoods")),
        total("grossMargin", margin),
        Figure {
            key: "production",
            level: StatementLevel::Subtotal,
            value: production,
        },
        line("salesServices", v("salesServices")),
        line("stockChange", v("stockChange")),
        line("ownWork", v("ownWork")),
        Figure {
            key: "consumption",
            level: StatementLevel::Subtotal,
            value: consumption,
        },
        line("purchasesMaterials", v("purchasesMaterials")),
        line("externalCharges", v("externalCharges")),
        total("valueAdded", value_added),
        line("operatingGrants", v("operatingGrants")),
        line("taxes", v("taxes")),
        line("staff", v("staff")),
        total("ebitda", ebitda),
        line("otherOperatingProducts", v("otherOperatingProducts")),
        line("otherOperatingCharges", v("otherOperatingCharges")),
        line("operatingReversals", v("operatingReversals")),
        line("operatingAllowances", v("operatingAllowances")),
        total("operatingResult", operating),
        total("financialResult", v("financialResult")),
        total("currentResult", current),
        total("nonCurrentResult", v("nonCurrentResult")),
        line("otherResult", others),
        line("incomeTax", v("incomeTax")),
        total("netResult", result),
    ]
}

/// Accounts (4 digits) of each CAF line and the sign that adds it.
const CAF_LINES: &[(&str, &[&str], i64)] = &[
    (
        "operatingAllowancesCaf",
        &["6191", "6192", "6193", "6194", "6195"],
        1,
    ),
    ("financialAllowancesCaf", &["6391", "6392", "6393"], 1),
    (
        "nonCurrentAllowancesCaf",
        &["6591", "6592", "6593", "6594", "6595"],
        1,
    ),
    (
        "operatingReversalsCaf",
        &["7191", "7192", "7193", "7194", "7195"],
        -1,
    ),
    ("financialReversalsCaf", &["7391", "7392", "7393"], -1),
    (
        "nonCurrentReversalsCaf",
        &["757", "7591", "7592", "7593", "7594", "7595"],
        -1,
    ),
    ("disposalProceedsCaf", &["751"], -1),
    ("disposedAssetsCaf", &["651"], 1),
];

/// Capacité d'autofinancement, additive method. `items` are the
/// consolidated lines (4 digits) behind `s`.
pub fn caf(s: &Statements, items: &[Item]) -> Vec<Figure> {
    let result = net(&s.income, "netResult");
    let mut out = vec![line("netResultCaf", result)];
    let mut caf = result;
    for (key, prefixes, sign) in CAF_LINES {
        // Shown as a positive allowance or reversal; added with its sign.
        let amount: i64 = items
            .iter()
            .filter(|i| i.kind == BalanceRowKind::Account)
            .filter(|i| prefixes.iter().any(|p| i.code.starts_with(p)))
            .map(|i| i.cents * sign)
            .sum();
        caf += amount * sign;
        out.push(line(key, amount));
    }
    out.push(total("caf", caf));
    out
}

/// One bar of the SIG cascade: i18n key, `true` for a total (drawn from
/// zero), signed amount (an effect on the result).
pub type Step = (&'static str, bool, i64);

/// SIG cascade from revenue to the net result, through the value added
/// and the EBITDA; each total equals the running sum of the effects.
pub fn cascade(tfr: &[Figure]) -> Vec<Step> {
    let v = |k: &str| tfr.iter().find(|f| f.key == k).map_or(0, |f| f.value);
    let revenue = v("salesGoods") + v("salesServices");
    vec![
        ("revenue", true, revenue),
        ("otherProduction", false, v("stockChange") + v("ownWork")),
        ("purchases", false, -(v("purchasesGoods") + v("consumption"))),
        ("valueAdded", true, v("valueAdded")),
        ("taxesGrants", false, v("operatingGrants") - v("taxes")),
        ("staff", false, -v("staff")),
        ("ebitda", true, v("ebitda")),
        ("operatingOther", false, v("operatingResult") - v("ebitda")),
        ("financialResult", false, v("financialResult")),
        ("nonCurrent", false, v("nonCurrentResult") + v("otherResult")),
        ("incomeTax", false, -v("incomeTax")),
        ("netResult", true, v("netResult")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::statements::build;

    fn item(code: &str, cents: i64) -> Item {
        Item {
            kind: BalanceRowKind::Account,
            code: code.into(),
            cents,
        }
    }

    fn value(f: &[Figure], key: &str) -> i64 {
        f.iter().find(|x| x.key == key).map_or(i64::MIN, |x| x.value)
    }

    fn sample() -> Vec<Item> {
        vec![
            item("7111", -1_000),
            item("6111", 600),
            item("7121", -5_000),
            item("6125", 300),
            item("6131", 700),
            item("6161", 100),
            item("6171", 2_000),
            item("7161", -50),
            item("6193", 400),
            item("7196", -30),
            item("6311", 200),
            item("7511", -90),
            item("6513", 60),
            item("7571", -20),
            item("6701", 250),
            item("5141", -1_520),
        ]
    }

    #[test]
    fn the_tfr_rebuilds_the_cpc_result() {
        let items = sample();
        let s = build(&items);
        let t = tfr(&s);
        assert_eq!(revenue(&s), 6_000);
        assert_eq!(value(&t, "grossMargin"), 400);
        assert_eq!(value(&t, "production"), 5_000);
        assert_eq!(value(&t, "consumption"), 1_000);
        assert_eq!(value(&t, "valueAdded"), 4_400);
        assert_eq!(value(&t, "ebitda"), 2_350);
        // 2 350 + 30 (reversal) − 400 (allowance).
        assert_eq!(value(&t, "operatingResult"), 1_980);
        assert_eq!(value(&t, "currentResult"), 1_780);
        assert_eq!(value(&t, "netResult"), 1_780 + 50 - 250);
        assert_eq!(
            value(&t, "netResult"),
            s.income.iter().find(|r| r.key == "netResult").map_or(0, Row::net)
        );
    }

    #[test]
    fn the_caf_adds_back_allowances_and_removes_disposals() {
        let items = sample();
        let s = build(&items);
        let c = caf(&s, &items);
        assert_eq!(value(&c, "operatingAllowancesCaf"), 400);
        // A reversal on current assets (7196) stays out of the CAF.
        assert_eq!(value(&c, "operatingReversalsCaf"), 0);
        assert_eq!(value(&c, "nonCurrentReversalsCaf"), 20);
        assert_eq!(value(&c, "disposalProceedsCaf"), 90);
        assert_eq!(value(&c, "disposedAssetsCaf"), 60);
        // 1 580 + 400 − 20 − 90 + 60.
        assert_eq!(value(&c, "caf"), 1_930);
    }

    #[test]
    fn the_cascade_totals_are_the_running_sum_of_the_effects() {
        let items = sample();
        let steps = cascade(&tfr(&build(&items)));
        let mut running = 0;
        for (key, total, amount) in &steps {
            if *total {
                if *key != "revenue" {
                    assert_eq!(running, *amount, "{key}");
                }
                running = *amount;
            } else {
                running += amount;
            }
        }
        assert_eq!(steps.last().map(|s| s.0), Some("netResult"));
    }
}
