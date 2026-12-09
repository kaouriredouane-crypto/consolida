use proptest::prelude::*;

use super::*;

fn asset(method: Method, in_service: &str, cost: i64, life_months: i32) -> Asset {
    Asset {
        entity: "UA".into(),
        code: "A1".into(),
        label: "Bien".into(),
        account: "2332".into(),
        in_service: in_service.into(),
        cost,
        life_months,
        method,
        disposal_date: None,
        disposal_price: None,
    }
}

fn d(s: &str) -> i64 {
    day(s).unwrap()
}

#[test]
fn dates_round_trip_and_fiscal_years() {
    for s in ["1970-01-01", "2024-02-29", "2026-09-01", "2199-12-31"] {
        assert_eq!(date(d(s)), s);
    }
    assert_eq!(day("2025-02-29"), None);
    assert_eq!(day("2025-13-01"), None);
    assert_eq!(fiscal_year(2026, 9, 9), 2027);
    assert_eq!(fiscal_year(2027, 8, 9), 2027);
    assert_eq!(fiscal_year(2027, 8, 1), 2027);
    assert_eq!(fiscal_bounds(2027, 9), (d("2026-09-01"), d("2027-08-31")));
    assert_eq!(fiscal_bounds(2027, 1), (d("2027-01-01"), d("2027-12-31")));
    assert_eq!(month_end("2027-02"), Some(d("2027-02-28")));
}

#[test]
fn accounts_of_a_rubric() {
    assert_eq!(rubric("2332").as_deref(), Some("233"));
    assert_eq!(rubric("2832"), None);
    assert_eq!(rubric("6193"), None);
    assert_eq!(depreciation_account("2321").as_deref(), Some("2832"));
    assert_eq!(depreciation_account("2211").as_deref(), Some("2821"));
    assert_eq!(depreciation_account("2311"), None);
    assert_eq!(depreciation_account("2481"), None);
    assert_eq!(depreciation_account("2392"), None);
    assert_eq!(dotation_account("2321"), Some("6193"));
    assert_eq!(dotation_account("2111"), Some("6191"));
    assert_eq!(dotation_account("2481"), None);
    assert_eq!(coefficient(3), Some(150));
    assert_eq!(coefficient(6), Some(200));
    assert_eq!(coefficient(10), Some(300));
    assert_eq!(coefficient(2), None);
}

#[test]
fn linear_is_prorated_to_the_day() {
    let a = asset(Method::Linear, "2025-01-01", 100_000_000, 60);
    // 2025-01-01 → 2030-01-01: 1 826 days; 365 elapsed at the year end.
    assert_eq!(depreciation_at(&a, 1, d("2025-12-31")), 19_989_047);
    assert_eq!(depreciation_at(&a, 1, d("2024-12-31")), 0);
    assert_eq!(depreciation_at(&a, 1, d("2029-12-31")), 100_000_000);
    assert_eq!(depreciation_at(&a, 1, d("2040-01-01")), 100_000_000);
    let p = plan(&a, 1);
    assert_eq!(p.len(), 5);
    assert_eq!(p.iter().map(|y| y.dotation).sum::<i64>(), 100_000_000);
    assert_eq!(p[4].closing, 0);
    assert_eq!(p[1].opening, p[0].closing);
}

#[test]
fn declining_follows_the_moroccan_coefficients_and_switches_to_linear() {
    // 5 years: coefficient 2, rate 40 %; acquired in April, calendar year.
    let a = asset(Method::Declining, "2025-04-15", 10_000_000, 60);
    let p = plan(&a, 1);
    let dot: Vec<i64> = p.iter().map(|y| y.dotation).collect();
    assert_eq!(dot, vec![3_000_000, 2_800_000, 1_680_000, 1_260_000, 1_260_000]);
    assert_eq!(p[4].closing, 0);
    // Within the year, month by month (June closing: 3 of 9 months).
    assert_eq!(depreciation_at(&a, 1, d("2025-06-30")), 1_000_000);
    assert_eq!(depreciation_at(&a, 1, d("2025-06-29")), 666_667);
    assert_eq!(depreciation_at(&a, 1, d("2025-03-31")), 0);
    // A fiscal year opening in September: April to August = 5 months.
    let s = plan(&a, 9);
    assert_eq!(s[0].fiscal_year, 2025);
    assert_eq!(s[0].dotation, 10_000_000 * 40 / 100 * 5 / 12 + 1);
}

#[test]
fn a_disposal_stops_the_depreciation() {
    let mut a = asset(Method::Linear, "2025-01-01", 100_000_000, 60);
    a.disposal_date = Some("2026-06-30".into());
    a.disposal_price = Some(80_000_000);
    let at = depreciation_at(&a, 1, d("2026-06-30"));
    assert_eq!(depreciation_at(&a, 1, d("2028-12-31")), at);
    let (nbv, gain) = disposal_result(&a, 1).unwrap();
    assert_eq!(nbv, 100_000_000 - at);
    assert_eq!(gain, 80_000_000 - nbv);
    assert_eq!(plan(&a, 1).len(), 2);
    assert!(a.held_on(d("2026-06-29")));
    assert!(!a.held_on(d("2026-06-30")));

    // Declining: up to the end of the month of disposal (3 of 12 months).
    let mut b = asset(Method::Declining, "2025-01-10", 10_000_000, 60);
    b.disposal_date = Some("2026-03-05".into());
    let p = plan(&b, 1);
    assert_eq!(
        p.iter().map(|y| y.dotation).collect::<Vec<_>>(),
        vec![4_000_000, 600_000]
    );
}

#[test]
fn validation_refuses_what_cannot_be_depreciated() {
    assert_eq!(asset(Method::Linear, "2025-01-01", 1, 60).validate(), Ok(()));
    assert_eq!(
        asset(Method::Linear, "2025-02-30", 1, 60).validate(),
        Err("assets.errors.inService")
    );
    assert_eq!(
        asset(Method::Linear, "2025-01-01", 0, 60).validate(),
        Err("assets.errors.cost")
    );
    assert_eq!(
        asset(Method::Linear, "2025-01-01", 1, 0).validate(),
        Err("assets.errors.life")
    );
    assert_eq!(
        asset(Method::Declining, "2025-01-01", 1, 24).validate(),
        Err("assets.errors.declining")
    );
    assert_eq!(
        asset(Method::Declining, "2025-01-01", 1, 66).validate(),
        Err("assets.errors.declining")
    );
    let mut land = asset(Method::Linear, "2025-01-01", 1, 60);
    land.account = "2311".into();
    assert_eq!(land.validate(), Err("assets.errors.notDepreciable"));
    land.method = Method::None;
    assert_eq!(land.validate(), Ok(()));
    land.account = "2832".into();
    assert_eq!(land.validate(), Err("assets.errors.account"));
    let mut sold = asset(Method::Linear, "2025-01-01", 1, 60);
    sold.disposal_price = Some(1);
    assert_eq!(sold.validate(), Err("assets.errors.disposalDate"));
    sold.disposal_date = Some("2024-12-31".into());
    assert_eq!(sold.validate(), Err("assets.errors.disposalDate"));
}

proptest! {
    /// A plan never charges more than the cost, never goes backwards, and
    /// a plan run to its end charges exactly the cost.
    #[test]
    fn a_plan_charges_the_cost_once(
        cost in 1i64..10_000_000_000,
        years in 3i32..=40,
        extra in 0i32..12,
        declining in any::<bool>(),
        start in 0i64..20_000,
        fy_start in 1u32..=12,
    ) {
        let method = if declining { Method::Declining } else { Method::Linear };
        let life = if declining { years * 12 } else { years * 12 + extra };
        let a = asset(method, &date(d("2000-01-01") + start), cost, life);
        let p = plan(&a, fy_start);
        prop_assert_eq!(p.iter().map(|y| y.dotation).sum::<i64>(), cost);
        prop_assert!(p.iter().all(|y| y.dotation >= 0 && y.closing >= 0));
        let mut last = 0;
        for k in 0..(life as i64 / 6 + 4) {
            let at = depreciation_at(&a, fy_start, a.start() + k * 180);
            prop_assert!(at >= last && at <= cost);
            last = at;
        }
    }
}
