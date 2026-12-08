use proptest::prelude::*;

use super::*;
use crate::balance::BalanceRowKind as K;

fn item(code: &str, cents: i64) -> Item {
    Item {
        kind: K::Account,
        code: code.into(),
        cents,
    }
}

fn special(kind: K, cents: i64) -> Item {
    Item {
        kind,
        code: String::new(),
        cents,
    }
}

fn find<'a>(rows: &'a [Row], key: &str) -> &'a Row {
    rows.iter()
        .find(|r| r.key == key)
        .unwrap_or_else(|| panic!("no row {key}"))
}

fn sample() -> Vec<Item> {
    vec![
        item("2332", 10_000),
        item("2832", -3_000),
        item("3421", 2_000),
        item("3942", -500),
        item("5141", 1_500),
        item("1111", -6_000),
        item("1481", -2_000),
        item("4411", -1_000),
        item("7121", -5_000),
        item("6171", 3_000),
        item("6125", 200),
        item("6311", 500),
        item("6701", 300),
    ]
}

#[test]
fn a_balanced_balance_gives_cgnc_statements_that_tie() {
    let s = build(&sample());
    let a = &s.assets;
    assert_eq!(
        (find(a, "tangible").gross, find(a, "tangible").depreciation),
        (10_000, 3_000)
    );
    assert_eq!(find(a, "totalFixedAssets").net(), 7_000);
    assert_eq!(find(a, "receivables").net(), 1_500);
    assert_eq!(find(a, "cashAssets").net(), 1_500);
    assert_eq!(find(a, "totalAssets").net(), 10_000);
    let l = &s.liabilities;
    assert_eq!(find(l, "capital").net(), 6_000);
    assert_eq!(find(l, NET_INCOME).net(), 1_000);
    assert_eq!(find(l, "totalEquity").net(), 7_000);
    assert_eq!(find(l, "totalPermanent").net(), 9_000);
    assert_eq!(find(l, "payables").net(), 1_000);
    assert_eq!(find(l, "totalLiabilities").net(), 10_000);
    let i = &s.income;
    assert_eq!(find(i, "salesServices").net(), 5_000);
    assert_eq!(find(i, "totalOperatingCharges").net(), 3_200);
    assert_eq!(find(i, "operatingResult").net(), 1_800);
    assert_eq!(find(i, "financialResult").net(), -500);
    assert_eq!(find(i, "currentResult").net(), 1_300);
    assert_eq!(find(i, "preTaxResult").net(), 1_300);
    assert_eq!(find(i, "incomeTax").net(), 300);
    assert_eq!(find(i, "netResult").net(), 1_000);
    assert!(s.unmapped.is_empty());
}

#[test]
fn gaps_translation_and_unmapped_accounts_stay_on_dedicated_lines() {
    let mut items = sample();
    items.push(special(K::SheetGap, -50));
    items.push(special(K::ResultGap, -20));
    items.push(special(K::Translation, -30));
    items.push(item("3811", 40));
    items.push(item("6991", 60));
    let s = build(&items);
    assert_eq!(find(&s.liabilities, SHEET_GAP_LIABILITIES).net(), 50);
    assert_eq!(find(&s.assets, SHEET_GAP_ASSETS).net(), 0);
    assert_eq!(find(&s.liabilities, TRANSLATION).net(), 30);
    assert_eq!(find(&s.assets, UNCLASSIFIED_ASSETS).net(), 40);
    assert_eq!(find(&s.income, RESULT_GAP).net(), 20);
    assert_eq!(find(&s.income, UNCLASSIFIED_RESULT).net(), -60);
    // 1 000 + 20 (gap) − 60 (unclassified charge).
    assert_eq!(find(&s.income, "netResult").net(), 960);
    assert_eq!(find(&s.liabilities, NET_INCOME).net(), 960);
    assert_eq!(s.unmapped, vec!["3811".to_owned(), "6991".to_owned()]);
    assert!(find(&s.income, RESULT_GAP).optional);
}

#[test]
fn account_119_adds_to_the_net_income_and_the_longest_prefix_wins() {
    assert_eq!(row_of(K::Account, "2832", -1), "tangible");
    assert_eq!(row_of(K::Account, "2951", -1), "financial");
    assert_eq!(row_of(K::Account, "5900", -1), "cashAssets");
    assert_eq!(row_of(K::Account, "6145", 1), "externalCharges");
    assert_eq!(row_of(K::Account, "1191", -1), NET_INCOME);
    assert_eq!(row_of(K::SheetGap, "", 5), SHEET_GAP_ASSETS);
    let mut items = sample();
    items.push(item("1191", -100));
    items.push(item("5141", 100));
    let s = build(&items);
    assert_eq!(find(&s.liabilities, NET_INCOME).net(), 1_100);
    assert_eq!(find(&s.assets, "totalAssets").net(), 10_100);
    assert_eq!(find(&s.liabilities, "totalLiabilities").net(), 10_100);
}

const CODES: &[&str] = &[
    "2111", "2220", "2332", "2355", "2410", "2510", "2700", "2832", "2930", "3111", "3421", "3481", "3500",
    "3700", "3942", "5141", "5900", "1111", "1140", "1161", "1191", "1311", "1481", "1500", "1700", "4411",
    "4481", "4500", "4700", "5520", "7111", "7121", "7190", "7381", "7511", "6121", "6142", "6171", "6193",
    "6311", "6331", "6513", "6701", "3811", "6991", "2800", "4900",
];

proptest! {
    #[test]
    fn total_assets_equal_total_liabilities_and_the_result_ties(
        picks in proptest::collection::vec((0usize..47, -1_000_000i64..1_000_000), 1..40),
        gaps in (-5_000i64..5_000, -5_000i64..5_000, -5_000i64..5_000),
    ) {
        let mut items: Vec<Item> = picks.iter().map(|(i, c)| item(CODES[*i], *c)).collect();
        items.push(special(K::SheetGap, gaps.0));
        items.push(special(K::ResultGap, gaps.1));
        items.push(special(K::Translation, gaps.2));
        let sum: i64 = items.iter().map(|i| i.cents).sum();
        items.push(item("5141", -sum));
        let s = build(&items);
        prop_assert_eq!(
            find(&s.assets, "totalAssets").net(),
            find(&s.liabilities, "totalLiabilities").net()
        );
        let account_119: i64 = items.iter().filter(|i| i.code.starts_with("119")).map(|i| -i.cents).sum();
        prop_assert_eq!(
            find(&s.income, "netResult").net() + account_119,
            find(&s.liabilities, NET_INCOME).net()
        );
    }
}
