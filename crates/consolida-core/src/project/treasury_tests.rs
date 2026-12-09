//! Treasury indicators through the service (v1.6.0).

use super::demo_project::open_demo;
use super::service::{TreasuryDrillRequest, TreasuryRequest, TreasuryVatRequest, TreasuryView};
use crate::treasury::{delay, with_vat};

const T: i64 = 1_798_761_600_000;

fn req() -> TreasuryRequest {
    TreasuryRequest {
        version: "R2027".into(),
        period: None,
    }
}

fn amount(v: &TreasuryView, key: &str) -> i64 {
    v.amounts
        .iter()
        .find(|a| a.key == key)
        .map(|a| a.value)
        .unwrap_or_else(|| panic!("no amount {key}"))
}

fn indicator(v: &TreasuryView, key: &str) -> (Option<i64>, Option<i64>) {
    let i = v
        .indicators
        .iter()
        .find(|i| i.key == key)
        .unwrap_or_else(|| panic!("no indicator {key}"));
    (i.value, i.previous)
}

#[test]
fn the_demo_treasury_follows_the_consolidated_balance() {
    let mut s = open_demo(T).unwrap();
    let v = s.treasury(req(), T).unwrap();
    assert_eq!(v.period.as_deref(), Some("2027-03"));
    assert_eq!(v.start_period.as_deref(), Some("2026-09"));
    assert_eq!(v.days, 212);
    assert!(v.warnings.is_empty(), "{:?}", v.warnings);
    assert!(v.can_edit);
    // DSO = receivables / revenue TTC × days, the revenue taken with VAT.
    let receivables = amount(&v, "receivables");
    assert!(receivables > 0);
    assert_eq!(amount(&v, "revenueTtc"), with_vat(amount(&v, "revenue"), 2_000));
    assert_eq!(
        indicator(&v, "dso").0,
        delay(receivables, amount(&v, "revenueTtc"), 212)
    );
    assert!(indicator(&v, "dpo").0.is_some());
    // The trend ends on the closing month; the previous month is compared.
    assert_eq!(v.series.last().map(|p| p.period.as_str()), Some("2027-03"));
    assert_eq!(
        v.series.len(),
        7,
        "{:?} {:?}",
        v.series.iter().map(|p| &p.period).collect::<Vec<_>>(),
        v.periods
    );
    assert_eq!(v.series.first().map(|p| p.period.as_str()), Some("2026-09"));
    assert_eq!(indicator(&v, "netCash").0, Some(amount(&v, "netCash")));
    assert!(indicator(&v, "netCash").1.is_some());
    assert_eq!(v.entities.len(), 4);
}

#[test]
fn a_vat_rate_changes_the_dso_and_is_journaled() {
    let mut s = open_demo(T).unwrap();
    let before = s.treasury(req(), T).unwrap();
    for e in &before.entities {
        s.treasury_set_vat(
            TreasuryVatRequest {
                entity: e.entity.clone(),
                vat_bps: 0,
            },
            T,
        )
        .unwrap();
    }
    let after = s.treasury(req(), T).unwrap();
    assert!(after.entities.iter().all(|e| e.vat_bps == 0));
    assert_eq!(amount(&after, "revenueTtc"), amount(&after, "revenue"));
    assert!(indicator(&after, "dso").0 > indicator(&before, "dso").0);
    let bad = s.treasury_set_vat(
        TreasuryVatRequest {
            entity: "UA".into(),
            vat_bps: 10_001,
        },
        T,
    );
    assert!(bad.is_err());
}

#[test]
fn an_amount_leads_to_its_source_lines() {
    let mut s = open_demo(T).unwrap();
    let lines = s
        .treasury_drill(
            TreasuryDrillRequest {
                request: req(),
                key: "receivables".into(),
                entity: None,
            },
            T,
        )
        .unwrap();
    assert!(!lines.is_empty());
    assert!(lines.iter().all(|l| l.source_code.starts_with("342")));
    let one = s
        .treasury_drill(
            TreasuryDrillRequest {
                request: req(),
                key: "receivables".into(),
                entity: Some("UA".into()),
            },
            T,
        )
        .unwrap();
    assert!(one.iter().all(|l| l.entity == "UA"));
}

#[test]
fn the_trend_skips_the_months_without_a_balance_sheet() {
    let mut s = open_demo(T).unwrap();
    // R2026 has a balance sheet at one month only.
    let v = s
        .treasury(
            TreasuryRequest {
                version: "R2026".into(),
                period: None,
            },
            T,
        )
        .unwrap();
    assert!(v.series.len() <= 2, "{:?}", v.series);
    assert!(v.periods.len() > v.series.len());
}
