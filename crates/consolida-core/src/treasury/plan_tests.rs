use proptest::prelude::*;

use super::plan::*;

fn month(sales: i64, purchases: i64, staff: i64) -> MonthFlows {
    MonthFlows {
        sales,
        purchases,
        staff,
        ..MonthFlows::default()
    }
}

fn values(p: &Plan, key: &str) -> Vec<i64> {
    p.line(key).map(|l| l.values.clone()).unwrap_or_default()
}

#[test]
fn result_accounts_fall_in_cash_buckets() {
    assert_eq!(bucket("7121"), Some(Bucket::Sales));
    assert_eq!(bucket("6111"), Some(Bucket::Purchases));
    assert_eq!(bucket("6114"), None);
    assert_eq!(bucket("6134"), Some(Bucket::Purchases));
    assert_eq!(bucket("6171"), Some(Bucket::Staff));
    assert_eq!(bucket("6161"), Some(Bucket::Taxes));
    assert_eq!(bucket("6193"), None);
    assert_eq!(bucket("6311"), Some(Bucket::Financial));
    assert_eq!(bucket("6701"), None);
    assert_eq!(bucket("7161"), Some(Bucket::OtherReceipts));
    assert_eq!(bucket("7130"), None);
    assert_eq!(bucket("7513"), None);
    assert_eq!(bucket("3421"), None);
    let mut m = MonthFlows::default();
    m.add("7121", -10_000);
    m.add("6171", 4_000);
    assert_eq!((m.sales, m.staff), (10_000, 4_000));
}

#[test]
fn a_delay_shifts_a_month_on_one_or_two_months() {
    // Paid 45 days later: half in the next month, half in the one after.
    assert_eq!(spread(1_000, 450, 300, 4), vec![0, 500, 500, 0]);
    // 30 days: the whole next month.
    assert_eq!(spread(1_000, 300, 300, 4), vec![0, 1_000, 0, 0]);
    // Beyond the horizon: dropped.
    assert_eq!(spread(1_000, 450, 300, 2), vec![0, 500]);
    // No delay, no length: the month itself.
    assert_eq!(spread(1_000, 0, 0, 2), vec![1_000, 0]);
}

#[test]
fn the_plan_collects_pays_and_closes_the_cash() {
    let input = EntityInput {
        opening_cash: 100_000,
        opening_receivables: 30_000,
        opening_payables: 12_000,
        vat_bps: 2_000,
        dso: 450,
        dpo: 300,
        closing_vat: 1_000,
        months: vec![month(50_000, 20_000, 10_000); 4],
        manual: vec![
            (Manual::Investments, 1, 5_000),
            (Manual::PartnerAccounts, 2, -700),
        ],
        investments: vec![],
    };
    let p = entity_plan(&input);
    // Opening receivables over 45 days: 2/3 then 1/3; sales TTC 60 000
    // collected half one month later, half two months later.
    assert_eq!(
        values(&p, "customers"),
        vec![20_000, 10_000 + 30_000, 60_000, 60_000]
    );
    // Payables over 30 days, purchases TTC 24 000 paid the next month.
    assert_eq!(values(&p, "suppliers"), vec![-12_000, -24_000, -24_000, -24_000]);
    // VAT of the closing month, then (10 000 − 4 000) each next month.
    assert_eq!(values(&p, "vat"), vec![-1_000, -6_000, -6_000, -6_000]);
    assert_eq!(values(&p, "staff"), vec![-10_000; 4]);
    assert_eq!(values(&p, "investments"), vec![0, -5_000, 0, 0]);
    assert_eq!(values(&p, "partnerAccounts"), vec![0, 0, -700, 0]);
    let net = values(&p, "netFlow");
    let closing = values(&p, "closingCash");
    let mut cash = 100_000;
    for (n, c) in net.iter().zip(&closing) {
        cash += n;
        assert_eq!(cash, *c);
    }
    assert_eq!(p.lines.len(), LINES.len());
}

#[test]
fn a_vat_credit_is_carried_forward() {
    let input = EntityInput {
        vat_bps: 2_000,
        closing_vat: -3_000,
        months: vec![month(10_000, 0, 0); 3],
        ..EntityInput::default()
    };
    // Closing credit 3 000; month 0 VAT 2 000 → credit 1 000; month 1 → 1 000 due.
    assert_eq!(values(&entity_plan(&input), "vat"), vec![0, 0, -1_000]);
}

#[test]
fn weeks_spread_the_months_and_keep_the_cents() {
    let months = months_after("2027-03", 3);
    assert_eq!(months, vec!["2027-04", "2027-05", "2027-06"]);
    let (list, cover) = weeks(&months, 13);
    assert_eq!(list.len(), 13);
    assert_eq!(list[0].start, "2027-04-01");
    assert_eq!(list[12].end, "2027-06-30");
    let input = EntityInput {
        opening_cash: 5_000,
        months: vec![month(31_000, 7_001, 3_333); 3],
        ..EntityInput::default()
    };
    let monthly = entity_plan(&input);
    let weekly = to_weeks(&monthly, &months, &cover);
    // 13 weeks = 91 days = April to June: the totals are the same.
    for key in ["customers", "suppliers", "staff", "netFlow"] {
        assert_eq!(
            values(&weekly, key).iter().sum::<i64>(),
            values(&monthly, key).iter().sum::<i64>(),
            "{key}"
        );
    }
    assert_eq!(
        values(&weekly, "closingCash").last(),
        values(&monthly, "closingCash").last()
    );
}

#[test]
fn the_group_adds_up_its_entities() {
    let a = entity_plan(&EntityInput {
        opening_cash: 1_000,
        months: vec![month(0, 0, 100); 2],
        ..EntityInput::default()
    });
    let b = entity_plan(&EntityInput {
        opening_cash: 2_000,
        months: vec![month(0, 0, 50); 2],
        ..EntityInput::default()
    });
    let g = sum(&[a, b], 2);
    assert_eq!(g.opening_cash, 3_000);
    assert_eq!(values(&g, "staff"), vec![-150, -150]);
    assert_eq!(values(&g, "closingCash"), vec![2_850, 2_700]);
}

proptest! {
    #[test]
    fn a_spread_inside_the_horizon_keeps_every_cent(
        amount in -10_000_000i64..10_000_000,
        start in 0i64..900,
        len in 0i64..1_200,
    ) {
        let parts = spread(amount, start, len, 12);
        prop_assert_eq!(parts.iter().sum::<i64>(), amount);
    }
}

#[test]
fn budgeted_investments_are_paid_with_vat_recovered_the_next_month() {
    let base = EntityInput {
        opening_cash: 1_000_000,
        vat_bps: 2_000,
        months: vec![month(50_000, 20_000, 0); 3],
        ..EntityInput::default()
    };
    let with = EntityInput {
        investments: vec![(0, 100_000, 20_000)],
        ..base.clone()
    };
    let (a, b) = (entity_plan(&base), entity_plan(&with));
    let line = |p: &Plan, k: &str| p.line(k).map(|l| l.values.clone()).unwrap_or_default();
    assert_eq!(line(&b, "budgetedInvestments"), vec![-120_000, 0, 0]);
    // Net VAT of month 1 (6 000 due) is paid in month 2; the 20 000
    // recovered leaves a credit of 14 000, absorbed by the next returns.
    assert_eq!(line(&a, "vat")[1], -6_000);
    assert_eq!(line(&b, "vat")[1], 0);
    assert_eq!(line(&b, "vat")[2], 0);
    let closing = |p: &Plan| line(p, "closingCash")[2];
    assert_eq!(closing(&a) - closing(&b), 120_000 - 12_000);
}
