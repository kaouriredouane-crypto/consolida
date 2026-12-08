//! Consolidated dashboard N / N-1 through the service (v1.5.2).

use super::demo_project::open_demo;
use super::service::{CgncDashboardView, CgncFigure, StatementsRequest};

const T: i64 = 1_798_761_600_000;

fn req(version: &str, compare: Option<&str>) -> StatementsRequest {
    StatementsRequest {
        version: version.into(),
        period: None,
        compare: compare.map(Into::into),
    }
}

fn fig<'a>(rows: &'a [CgncFigure], key: &str) -> &'a CgncFigure {
    rows.iter()
        .find(|r| r.key == key)
        .unwrap_or_else(|| panic!("no figure {key}"))
}

fn ind(v: &CgncDashboardView, key: &str) -> (Option<i64>, Option<i64>) {
    let i = v
        .indicators
        .iter()
        .find(|i| i.key == key)
        .unwrap_or_else(|| panic!("no indicator {key}"));
    (i.value, i.previous)
}

#[test]
fn the_demo_dashboard_ties_with_the_statements() {
    let mut s = open_demo(T).unwrap();
    let v = s.dashboard_cgnc(req("R2027", None), T).unwrap();
    let st = s.statements(req("R2027", None), T).unwrap();
    assert_eq!(v.compare.as_deref(), Some("R2026"));
    assert!(v.warnings.is_empty(), "{:?}", v.warnings);
    let cpc = |k: &str| st.income.iter().find(|l| l.key == k).unwrap();
    // The TFR ends on the net result of the CPC, N and N-1.
    let result = fig(&v.tfr, "netResult");
    assert_eq!(result.value, cpc("netResult").net);
    assert_eq!(result.previous, cpc("netResult").previous);
    assert_eq!(ind(&v, "netResult").0, Some(result.value));
    // The structure ties with the balance sheet.
    let total = |rows: &[CgncFigure]| -> i64 {
        rows.iter()
            .filter(|f| !f.key.starts_with("total"))
            .map(|f| f.value)
            .sum()
    };
    assert_eq!(total(&v.assets), fig(&v.assets, "totalAssets").value);
    assert_eq!(
        total(&v.liabilities),
        fig(&v.liabilities, "totalLiabilities").value
    );
    assert_eq!(
        fig(&v.assets, "totalAssets").value,
        fig(&v.liabilities, "totalLiabilities").value
    );
    assert!(fig(&v.assets, "totalAssets").previous.is_some());
    // The contributions add up to the consolidated amounts (§6.1).
    assert!(v.contributions.len() > 1);
    let sum = |f: fn(&super::service::CgncContribution) -> i64| v.contributions.iter().map(f).sum::<i64>();
    assert_eq!(sum(|c| c.revenue), v.contribution_total.revenue);
    assert_eq!(sum(|c| c.ebitda), v.contribution_total.ebitda);
    assert_eq!(sum(|c| c.net_result), v.contribution_total.net_result);
    assert_eq!(v.contribution_total.net_result, result.value);
    // Ratios are computed, with N-1.
    let (roe, roe_1) = ind(&v, "roe");
    assert!(roe.is_some() && roe_1.is_some());
    assert!(ind(&v, "ebitdaMargin").0.is_some());
    // A CPC line is drillable, a margin is not.
    assert!(v.tfr.iter().any(|f| f.drill));
    assert!(!fig(&v.tfr, "valueAdded").drill);
    assert!(fig(&v.caf, "caf").value != 0);
    // The cascade ends on the net result; a rise of the gearing is bad news.
    assert_eq!(v.cascade.last().map(|s| s.amount), Some(result.value));
    for i in &v.indicators {
        assert_eq!(i.delta, i.value.zip(i.previous).map(|(a, b)| a - b));
        if i.key == "gearing" {
            assert_eq!(i.favorable, i.delta.filter(|d| *d != 0).map(|d| d < 0));
        }
    }
}

#[test]
fn without_a_comparative_version_n_1_is_empty() {
    let mut s = open_demo(T).unwrap();
    let v = s.dashboard_cgnc(req("R2027", Some("")), T).unwrap();
    assert!(v.indicators.iter().all(|i| i.previous.is_none()));
    assert!(v.tfr.iter().all(|f| f.previous.is_none()));
    assert!(v.warnings.iter().any(|w| w.key == "noComparative"));
}
