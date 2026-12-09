//! Fixed assets through the service (v1.7.0).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{AssetPlanRequest, AssetSaveRequest, AssetsRequest, AssetsView, ProjectService};
use crate::assets::{Asset, Method};

const T: i64 = 1_798_761_600_000;

fn req(entity: Option<&str>) -> AssetsRequest {
    AssetsRequest {
        version: "R2027".into(),
        period: None,
        entity: entity.map(Into::into),
    }
}

fn rubric<'a>(v: &'a AssetsView, r: &str) -> &'a super::service::AssetRubric {
    v.rubrics
        .iter()
        .find(|l| l.rubric == r)
        .unwrap_or_else(|| panic!("no rubric {r}"))
}

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

#[test]
fn the_register_rolls_forward_and_reconciles_with_the_balance() {
    let mut s = open_demo(T).unwrap();
    let v = s.assets(req(Some("UA")), T).unwrap();
    assert_eq!(v.period.as_deref(), Some("2027-03"));
    assert_eq!(v.closing.as_deref(), Some("2027-03-31"));
    assert_eq!(v.fiscal_year, 2027);
    // Buildings: gross as in the balance, depreciation within one day.
    let b = rubric(&v, "232");
    assert_eq!(b.gross_gap, 0);
    assert!(b.dep_gap.abs() <= b.gross_closing / 9_000, "{}", b.dep_gap);
    assert_eq!(b.dep_closing, b.dep_opening + b.dotations - b.reversals);
    // Equipment: gross as in the balance; no 2833 in the balance.
    let m = rubric(&v, "233");
    assert_eq!(m.gross_gap, 0);
    assert_eq!(m.balance_dep, 0);
    assert!(m.dep_gap < 0);
    assert!(m.acquisitions > 0 && m.disposals > 0 && m.reversals > 0);
    assert_eq!(m.gross_closing, m.gross_opening + m.acquisitions - m.disposals);
    assert_eq!(m.dep_closing, m.dep_opening + m.dotations - m.reversals);
    assert_eq!(v.total.net, v.rubrics.iter().map(|l| l.net).sum::<i64>());
    let sold = v.assets.iter().find(|r| r.asset.code == "UA-MAT-00").unwrap();
    assert!(sold.disposed && sold.net == 0);
    assert_eq!(
        sold.disposal_gain.unwrap(),
        sold.asset.disposal_price.unwrap() - sold.disposal_net.unwrap()
    );
    assert!(v.dotations.iter().any(|d| d.account == "6193"));
    assert!(v.warnings.iter().any(|w| w.key == "assetGaps"));

    // The group adds up its entities.
    let g = s.assets(req(None), T).unwrap();
    let mut gross = 0;
    for e in &g.entities {
        gross += s.assets(req(Some(&e.entity)), T).unwrap().total.gross_closing;
    }
    assert_eq!(g.total.gross_closing, gross);
}

#[test]
fn an_asset_is_entered_planned_and_removed() {
    let mut s = open_demo(T).unwrap();
    let mut a = Asset {
        entity: "UA".into(),
        code: "UA-VEH-01".into(),
        label: "Véhicule".into(),
        account: "2340".into(),
        in_service: "2026-10-01".into(),
        cost: 30_000_000,
        life_months: 60,
        method: Method::Declining,
        disposal_date: None,
        disposal_price: None,
    };
    s.asset_save(
        AssetSaveRequest {
            asset: a.clone(),
            previous_code: None,
        },
        T,
    )
    .unwrap();
    let dup = s.asset_save(
        AssetSaveRequest {
            asset: a.clone(),
            previous_code: None,
        },
        T,
    );
    assert_eq!(dup.unwrap_err().message_key, "assets.errors.duplicate");
    let plan = s
        .asset_plan(
            AssetPlanRequest {
                entity: "UA".into(),
                code: "UA-VEH-01".into(),
            },
            T,
        )
        .unwrap();
    assert_eq!(plan.coefficient, Some(200));
    assert_eq!(plan.rate_bps, Some(4_000));
    assert_eq!(plan.depreciation_account.as_deref(), Some("2834"));
    assert_eq!(plan.years.iter().map(|y| y.dotation).sum::<i64>(), 30_000_000);
    // FY Sept–Aug: October to August = 11 months at 40 %.
    assert_eq!(plan.years[0].dotation, 11_000_000);

    let v = s.assets(req(Some("UA")), T).unwrap();
    assert!(rubric(&v, "234").acquisitions == 30_000_000);

    a.life_months = 24;
    let bad = s.asset_save(
        AssetSaveRequest {
            asset: a.clone(),
            previous_code: Some("UA-VEH-01".into()),
        },
        T,
    );
    assert_eq!(bad.unwrap_err().message_key, "assets.errors.declining");
    a.life_months = 48;
    a.code = "UA-VEH-02".into();
    s.asset_save(
        AssetSaveRequest {
            asset: a,
            previous_code: Some("UA-VEH-01".into()),
        },
        T,
    )
    .unwrap();
    let v = s.assets(req(Some("UA")), T).unwrap();
    assert!(v.assets.iter().any(|r| r.asset.code == "UA-VEH-02"));
    assert!(!v.assets.iter().any(|r| r.asset.code == "UA-VEH-01"));
    s.asset_delete(
        AssetPlanRequest {
            entity: "UA".into(),
            code: "UA-VEH-02".into(),
        },
        T,
    )
    .unwrap();
    let page = s.audit_page(0, 10, T).unwrap();
    assert!(page.entries.iter().any(|e| e.action == "FIXED_ASSET"));
    assert!(page.entries.iter().any(|e| e.action == "FIXED_ASSET_DELETE"));
}

#[test]
fn roles_see_and_edit_their_scope() {
    let mut s = demo_as("ctrl.ua");
    let v = s.assets(req(None), T).unwrap();
    assert_eq!(v.entities.len(), 1);
    assert!(v.assets.iter().all(|r| r.asset.entity == "UA" && r.can_edit));
    assert!(s.assets(req(Some("CC")), T).is_err());
    let foreign = s.asset_delete(
        AssetPlanRequest {
            entity: "CC".into(),
            code: "CC-BAT-01".into(),
        },
        T,
    );
    assert!(foreign.is_err());

    let mut d = demo_as("direction");
    let v = d.assets(req(None), T).unwrap();
    assert!(!v.assets.is_empty() && v.assets.iter().all(|r| !r.can_edit));
    assert!(d
        .asset_delete(
            AssetPlanRequest {
                entity: "UA".into(),
                code: "UA-BAT-01".into()
            },
            T
        )
        .is_err());
}
