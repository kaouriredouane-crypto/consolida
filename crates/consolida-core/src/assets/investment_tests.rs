use super::*;
use proptest::prelude::*;

fn project() -> Investment {
    Investment {
        version: "B2028".into(),
        entity: "UA".into(),
        code: "INV-01".into(),
        label: "Laboratoire".into(),
        account: "2332".into(),
        in_service: "2027-11-15".into(),
        cost: 120_000_001,
        life_months: 60,
        method: Method::Linear,
        vat_bps: None,
        schedule: vec![],
    }
}

#[test]
fn paid_in_full_in_the_month_put_in_service_by_default() {
    let p = payments(&project(), 2_000);
    assert_eq!(
        p,
        vec![Cash {
            period: "2027-11".into(),
            net: 120_000_001,
            vat: 24_000_000
        }]
    );
}

#[test]
fn a_schedule_splits_cost_and_vat_without_losing_a_cent() {
    let mut inv = project();
    inv.schedule = vec![
        Payment {
            period: "2027-12".into(),
            bps: 7_000,
        },
        Payment {
            period: "2027-09".into(),
            bps: 3_000,
        },
    ];
    assert_eq!(inv.validate(), Ok(()));
    let p = payments(&inv, 2_000);
    assert_eq!(p[0].period, "2027-09");
    assert_eq!(p[0].net + p[1].net, 120_000_001);
    assert_eq!(p[0].vat + p[1].vat, 24_000_000);
    assert_eq!(p[0].net, 36_000_000);
}

#[test]
fn validation_of_the_schedule_and_the_rate() {
    let mut inv = project();
    inv.schedule = vec![Payment {
        period: "2027-09".into(),
        bps: 5_000,
    }];
    assert_eq!(inv.validate(), Err("investments.errors.scheduleTotal"));
    inv.schedule[0].period = "2027-13".into();
    assert_eq!(inv.validate(), Err("investments.errors.schedule"));
    inv.schedule.clear();
    inv.vat_bps = Some(12_000);
    assert_eq!(inv.validate(), Err("investments.errors.vat"));
    inv.vat_bps = Some(0);
    inv.account = "2811".into();
    assert_eq!(inv.validate(), Err("assets.errors.account"));
    inv.account = "2332".into();
    inv.version = " ".into();
    assert_eq!(inv.validate(), Err("investments.errors.version"));
}

#[test]
fn monthly_dotations_add_up_to_the_depreciation_of_the_period() {
    let inv = project();
    let a = inv.as_asset();
    let months: Vec<String> = ["2027-10", "2027-11", "2027-12"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let d = monthly_dotations(&a, 9, &months);
    assert_eq!(d[0], 0);
    assert!(d[1] > 0 && d[2] > d[1]);
    let end = day("2027-12-31").unwrap_or(0);
    assert_eq!(d.iter().sum::<i64>(), depreciation_at(&a, 9, end));
}

proptest! {
    #[test]
    fn payments_always_sum_to_cost_and_vat(
        cost in 1i64..10_000_000_000,
        vat in 0i64..=10_000,
        a in 1i64..9_999,
    ) {
        let mut inv = project();
        inv.cost = cost;
        inv.schedule = vec![
            Payment { period: "2027-09".into(), bps: a },
            Payment { period: "2027-10".into(), bps: FULL - a },
        ];
        let p = payments(&inv, vat);
        prop_assert_eq!(p.iter().map(|c| c.net).sum::<i64>(), cost);
        prop_assert_eq!(p.iter().map(|c| c.vat).sum::<i64>(), share(cost, vat));
    }
}
