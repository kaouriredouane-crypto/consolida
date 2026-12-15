//! Phase 3 acceptance criterion: a query « whole holding, 12 months,
//! 3 versions » on one million facts answers in less than 1.5 s.
//! Phase 4: each dashboard page is computed in less than 2 s.

use std::sync::Mutex;
use std::time::Instant;

use consolida_core::consolidation::dashboard::{
    axis_report, bridge_report, data_controls, heatmap_report, kpi_report, line_report, pnl_statement,
    summary_report, trend_report, view_report, AxisRequest, BridgeRequest, BridgeTarget, DashboardRequest,
    HeatmapRequest, HeatmapRows, LineReportRequest, TrendRequest, ViewColumns, ViewMeasure, ViewRequest,
    ViewSpec, ViewVisual,
};
use consolida_core::consolidation::{
    consolidate, ConsolidationMode, ConsolidationRequest, Dataset, Dim, Perimeter, Prepared,
};
use consolida_core::project::data::{Fact, NewFact};
use consolida_core::project::model::{BusinessUnit, Entity};
use consolida_core::project::settings::{Account, IcRule, ProjectSettings, Version};
use consolida_core::security::permissions::Scope;

const FACTS: usize = 1_000_000;

/// The timed tests run one at a time: run in parallel, each one's dataset
/// generation competes for the CPU with the other's measured section.
static SERIAL: Mutex<()> = Mutex::new(());

fn account(code: &str, nature: &str) -> Account {
    Account {
        code: code.into(),
        parent: None,
        level: 1,
        label_fr: code.into(),
        label_en: code.into(),
        nature: nature.into(),
        family: if nature == "PRODUIT" {
            "REVENUE"
        } else {
            "EXTERNAL"
        }
        .into(),
        cgnc_ref: None,
        driver: None,
        sort: 0,
    }
}

fn dataset() -> Dataset {
    let entities: Vec<Entity> = (0..10)
        .map(|e| Entity {
            code: format!("E{e}"),
            name: format!("Entité {e}"),
            sector: "OTHER".into(),
            currency: "MAD".into(),
            fy_start_month: 9,
            ownership_bps: 10_000,
            in_scope_from: None,
            in_scope_to: None,
            active: true,
        })
        .collect();
    let bus: Vec<BusinessUnit> = (0..100)
        .map(|b| BusinessUnit {
            code: format!("B{b:03}"),
            name: format!("BU {b}"),
            entity: format!("E{}", b / 10),
            budget_type: "MIXTE".into(),
            role: "PRODUCTIVE".into(),
            owner: String::new(),
            active: true,
        })
        .collect();
    let mut accounts: Vec<Account> = (0..40)
        .map(|a| account(&format!("71{a:02}"), "PRODUIT"))
        .collect();
    accounts.extend((0..60).map(|a| account(&format!("61{a:02}"), "CHARGE")));
    let versions = ["B2027", "R2027", "A2027"];
    let periods: Vec<String> = (0..12)
        .map(|m| {
            let n = 2026 * 12 + 8 + m;
            format!("{:04}-{:02}", n / 12, n % 12 + 1)
        })
        .collect();
    let mut amounts = Vec::with_capacity(FACTS);
    let mut seed: u64 = 42;
    for i in 0..FACTS {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let r = (seed >> 33) as usize;
        let bu = r % 100;
        let a = &accounts[(r / 100) % accounts.len()];
        let partner = (r % 97 == 0).then(|| format!("E{}", (bu / 10 + 1) % 10));
        amounts.push(Fact {
            id: i as i64,
            batch: 1,
            data: NewFact {
                version: versions[i % 3].into(),
                entity: format!("E{}", bu / 10),
                bu: bus[bu].code.clone(),
                account: Some(a.code.clone()),
                period: periods[(r / 7) % 12].clone(),
                cents: (r % 5_000_000) as i64,
                partner,
                source_code: a.code.clone(),
                source_label: String::new(),
                row: i as u32 + 1,
            },
            superseded_by: None,
        });
    }
    Dataset {
        currency: "MAD".into(),
        entities,
        bus,
        settings: ProjectSettings {
            accounts,
            ic_rules: vec![IcRule {
                entity: "E0".into(),
                account: "6100".into(),
                partner: Some("E1".into()),
            }],
            versions: versions
                .iter()
                .map(|v| Version {
                    code: (*v).into(),
                    kind: if *v == "R2027" {
                        "REALISE"
                    } else {
                        "BUDGET_INITIAL"
                    }
                    .into(),
                    label: (*v).into(),
                    fiscal_year: 2027,
                    locked: false,
                    fx_rate_type: None,
                    reference: None,
                    statuses: Default::default(),
                })
                .collect(),
            ..ProjectSettings::default()
        },
        amounts,
        drivers: Vec::new(),
    }
}

#[test]
fn whole_holding_twelve_months_three_versions_on_a_million_facts() {
    let _serial = SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let data = Prepared::new(dataset());
    assert_eq!(data.fact_count(), FACTS);
    let req = ConsolidationRequest {
        perimeter: Perimeter::Holding,
        from: "2026-09".into(),
        to: "2027-08".into(),
        versions: vec!["B2027".into(), "R2027".into(), "A2027".into()],
        mode: ConsolidationMode::Consolidated,
        allocation: false,
        dims: vec![Dim::Account, Dim::Period],
        align_to: None,
    };
    let start = Instant::now();
    let cube = consolidate(&data, &req, &Scope::all()).unwrap();
    let elapsed = start.elapsed();
    println!("1 000 000 faits : {elapsed:?}, {} cellules", cube.cells.len());
    assert!(!cube.reciprocity.is_empty());
    assert!(elapsed.as_millis() < 1_500, "{elapsed:?}");
}

#[test]
fn each_dashboard_page_is_computed_in_less_than_two_seconds() {
    let _serial = SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let data = Prepared::new(dataset());
    let req = DashboardRequest {
        perimeter: Perimeter::Holding,
        from: "2026-09".into(),
        to: "2027-02".into(),
        reference: "B2027".into(),
        compare: "R2027".into(),
        prior: Some("A2027".into()),
        fiscal_from: "2026-09".into(),
        fiscal_to: "2027-08".into(),
        mode: ConsolidationMode::Consolidated,
        allocation: false,
        alignment: Default::default(),
    };
    let start = Instant::now();
    let summary = summary_report(&data, &req, &Scope::all()).unwrap();
    let summary_time = start.elapsed();
    let start = Instant::now();
    let pnl = pnl_statement(&data, &req, &Scope::all()).unwrap();
    let pnl_time = start.elapsed();
    println!(
        "synthèse : {summary_time:?} ; compte de résultat : {pnl_time:?}, {} lignes",
        pnl.rows.len()
    );
    assert_eq!(summary.kpis.len(), 6);
    assert!(summary_time.as_millis() < 2_000, "{summary_time:?}");
    assert!(pnl_time.as_millis() < 2_000, "{pnl_time:?}");

    // v0.5.1 pages: cascade, heat map, trends, axes, controls.
    let timed = |name: &str, f: &dyn Fn() -> bool| {
        let start = Instant::now();
        assert!(f(), "{name}");
        let t = start.elapsed();
        println!("{name} : {t:?}");
        assert!(t.as_millis() < 2_000, "{name} {t:?}");
    };
    let filters = req.clone();
    timed("cascade", &|| {
        bridge_report(
            &data,
            &BridgeRequest {
                filters: filters.clone(),
                target: BridgeTarget::Compare,
            },
            &Scope::all(),
        )
        .is_ok_and(|r| !r.by_line.is_empty())
    });
    timed("atterrissage", &|| {
        bridge_report(
            &data,
            &BridgeRequest {
                filters: filters.clone(),
                target: BridgeTarget::Landing,
            },
            &Scope::all(),
        )
        .is_ok()
    });
    timed("carte de chaleur", &|| {
        heatmap_report(
            &data,
            &HeatmapRequest {
                filters: filters.clone(),
                rows: HeatmapRows::Bu,
            },
            &Scope::all(),
        )
        .is_ok_and(|h| !h.rows.is_empty())
    });
    timed("tendances", &|| {
        trend_report(
            &data,
            &TrendRequest {
                filters: filters.clone(),
                months: 24,
            },
            &Scope::all(),
        )
        .is_ok_and(|t| t.periods.len() == 24)
    });
    timed("axes", &|| {
        axis_report(
            &data,
            &AxisRequest {
                filters: filters.clone(),
                axis: None,
            },
            &Scope::all(),
        )
        .is_ok()
    });
    timed("contrôles", &|| {
        data_controls(&data, &filters, &Scope::all()).is_ok()
    });

    // v0.5.2 pages: indicators, reporting by line, view builder.
    timed("KPI", &|| {
        kpi_report(&data, &filters, &Scope::all()).is_ok_and(|k| !k.sections.is_empty())
    });
    timed("reporting par poste", &|| {
        line_report(
            &data,
            &LineReportRequest {
                filters: filters.clone(),
                line: "F:EXTERNAL".into(),
            },
            &Scope::all(),
        )
        .is_ok()
    });
    timed("constructeur de vues", &|| {
        view_report(
            &data,
            &ViewRequest {
                filters: filters.clone(),
                spec: ViewSpec {
                    rows: vec![Dim::Bu, Dim::Family],
                    columns: ViewColumns::Periods,
                    measures: vec![ViewMeasure::Variance],
                    families: vec![],
                    visual: ViewVisual::Heatmap,
                },
            },
            &Scope::all(),
        )
        .is_ok_and(|v| !v.rows.is_empty())
    });
}
