//! v0.8.1 (EX-K03): custom KPIs, targets and benchmarks, reading of a KPI by
//! entity and BU, and the formula preview of the editor, on the demo.

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::settings::{CustomKpi, KpiTarget, SettingKind, SettingRecord};
use crate::consolidation::dashboard::{
    DashboardRequest, KpiDetailRequest, KpiDirection, KpiPreviewRequest, KpiTargetStatus, KpiValue,
    SectorKpiUnit, ALL_SECTORS,
};
use crate::consolidation::{ConsolidationMode, Perimeter};

const T: i64 = 1_798_761_600_000;

fn request() -> DashboardRequest {
    DashboardRequest {
        perimeter: Perimeter::Holding,
        from: "2026-09".into(),
        to: "2027-02".into(),
        reference: "B2027".into(),
        compare: "R2027".into(),
        prior: Some("R2026".into()),
        fiscal_from: "2026-09".into(),
        fiscal_to: "2027-08".into(),
        mode: ConsolidationMode::Consolidated,
        allocation: false,
        alignment: Default::default(),
    }
}

fn custom(code: &str, formula: &str) -> CustomKpi {
    CustomKpi {
        code: code.into(),
        label_fr: "Masse salariale par étudiant".into(),
        label_en: "Payroll per student".into(),
        sector: "HIGHER_EDUCATION".into(),
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("STUDENT".into()),
        direction: KpiDirection::Down,
        formula: formula.into(),
        reading_fr: String::new(),
        reading_en: String::new(),
    }
}

fn target(kpi: &str, entity: &str, value: Option<i64>, tolerance: i32) -> KpiTarget {
    KpiTarget {
        kpi: kpi.into(),
        entity: entity.into(),
        target: value,
        tolerance_bps: tolerance,
        benchmark: None,
        benchmark_source: String::new(),
    }
}

fn find(report: &crate::consolidation::dashboard::KpiReport, sector: &str, code: &str) -> KpiValue {
    report
        .sections
        .iter()
        .find(|s| s.sector == sector)
        .and_then(|s| s.kpis.iter().find(|k| k.code == code))
        .cloned()
        .unwrap_or_else(|| panic!("{sector} {code}"))
}

fn message(e: &crate::error::AppError) -> String {
    format!("{} {}", e.message_key, e.details.clone().unwrap_or_default())
}

#[test]
fn a_custom_kpi_is_validated_saved_and_computed() {
    let mut s = open_demo(T).unwrap();
    // Unknown function, code of the library, unknown driver: refused.
    let bad = s.save_setting(SettingRecord::CustomKpi(custom("PAYROLL_STUDENT", "FOO(1)")), T);
    assert!(message(&bad.unwrap_err()).contains("validation.kpiFormula"));
    let taken = s.save_setting(SettingRecord::CustomKpi(custom("EBITDA", "1")), T);
    assert!(message(&taken.unwrap_err()).contains("validation.kpiCode"));
    let driver = s.save_setting(
        SettingRecord::CustomKpi(custom("PAYROLL_STUDENT", r#"FAM("PERSONNEL") / DRV("NOPE")"#)),
        T,
    );
    assert!(message(&driver.unwrap_err()).contains("validation.kpiFormula"));

    let formula = r#"SAFE_DIV(FAM("PERSONNEL"), AVG(DRV("STUDENTS")))"#;
    s.save_setting(SettingRecord::CustomKpi(custom("PAYROLL_STUDENT", formula)), T)
        .unwrap();
    let report = s.kpi_report(request(), T).unwrap();
    let kpi = find(&report, "HIGHER_EDUCATION", "PAYROLL_STUDENT");
    assert!(kpi.custom);
    assert_eq!(kpi.formula, formula);
    assert!(kpi.compare.is_some_and(|v| v > 0));
    // The preview of the editor gives the same values.
    let preview = s
        .kpi_preview(
            KpiPreviewRequest {
                filters: request(),
                formula: formula.into(),
                unit: SectorKpiUnit::MoneyPerUnit,
                sector: "HIGHER_EDUCATION".into(),
            },
            T,
        )
        .unwrap();
    assert!(preview.error.is_none());
    assert_eq!((preview.reference, preview.compare), (kpi.reference, kpi.compare));
    assert_eq!(preview.entities, 2);
    // The driver read by the KPI cannot be deleted while the KPI exists.
    assert!(s.delete_setting(SettingKind::Driver, "STUDENTS", T).is_err());
    // An entity controller cannot create one.
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    assert!(s
        .save_setting(SettingRecord::CustomKpi(custom("OTHER", "1")), T)
        .is_err());
}

#[test]
fn the_preview_reports_the_first_problem_and_missing_drivers() {
    let mut s = open_demo(T).unwrap();
    let preview = |s: &mut super::service::ProjectService, f: &str| {
        s.kpi_preview(
            KpiPreviewRequest {
                filters: request(),
                formula: f.into(),
                unit: SectorKpiUnit::Percent,
                sector: ALL_SECTORS.into(),
            },
            T,
        )
        .unwrap()
    };
    let syntax = preview(&mut s, r#"SAFE_DIV(FAM("REVENUE"), "#);
    assert!(syntax.error.is_some() && syntax.compare.is_none());
    let unknown = preview(&mut s, r#"FAM("NOPE")"#);
    assert!(unknown.error.is_some());
    let missing = preview(&mut s, r#"SAFE_DIV(FAM("REVENUE"), DRV("RECEIVABLES"))"#);
    assert!(missing.error.is_none());
    assert_eq!(missing.missing_drivers, ["RECEIVABLES"]);
    let ok = preview(&mut s, r#"SAFE_DIV(RUB("EBITDA"), FAM("REVENUE"))"#);
    assert_eq!(ok.entities, 4);
    assert!(ok.compare.is_some());
}

#[test]
fn targets_are_prorated_and_entity_targets_override_the_group_target() {
    let mut s = open_demo(T).unwrap();
    let base = s.kpi_report(request(), T).unwrap();
    let ebitda = find(&base, ALL_SECTORS, "EBITDA");
    let actual = ebitda.compare.unwrap();
    // Annual target of twice the actual of 6 months: prorated, it equals the
    // actual (6 of 12 months) and is met.
    s.save_setting(
        SettingRecord::KpiTarget(target("EBITDA", "", Some(actual * 2), 0)),
        T,
    )
    .unwrap();
    let with = s.kpi_report(request(), T).unwrap();
    let ebitda = find(&with, ALL_SECTORS, "EBITDA");
    assert_eq!(ebitda.target, Some(actual));
    assert_eq!(ebitda.target_status, Some(KpiTargetStatus::Met));
    // A ratio read against a target: compared as is, with its tolerance.
    let share = find(&base, "HIGHER_EDUCATION", "VACATION_COST_SHARE");
    let v = share.compare.unwrap();
    s.save_setting(
        SettingRecord::KpiTarget(KpiTarget {
            benchmark: Some(2_500),
            benchmark_source: "Étude sectorielle".into(),
            ..target("VACATION_COST_SHARE", "", Some(v + v / 50), 500)
        }),
        T,
    )
    .unwrap();
    let r = s.kpi_report(request(), T).unwrap();
    let share = find(&r, "HIGHER_EDUCATION", "VACATION_COST_SHARE");
    assert_eq!(share.target_status, Some(KpiTargetStatus::Within));
    assert_eq!(share.tolerance_bps, Some(500));
    assert_eq!(share.benchmark, Some(2_500));
    assert_eq!(share.benchmark_source.as_deref(), Some("Étude sectorielle"));
    // An entity target overrides it in the detail by entity.
    s.save_setting(
        SettingRecord::KpiTarget(target("VACATION_COST_SHARE", "UB", Some(1), 500)),
        T,
    )
    .unwrap();
    let detail = s
        .kpi_detail(
            KpiDetailRequest {
                filters: request(),
                code: "VACATION_COST_SHARE".into(),
            },
            T,
        )
        .unwrap();
    let row = |code: &str| detail.rows.iter().find(|r| r.code == code && !r.is_bu).unwrap();
    assert_eq!(row("UB").target, Some(1));
    assert_eq!(row("UB").target_status, Some(KpiTargetStatus::Outside));
    assert_eq!(row("UA").target, Some(v + v / 50));
    // Invalid targets are refused; a KPI with targets cannot be deleted.
    let empty = s.save_setting(SettingRecord::KpiTarget(target("EBITDA", "UA", None, 0)), T);
    assert!(message(&empty.unwrap_err()).contains("validation.kpiTargetEmpty"));
    let unknown = s.save_setting(SettingRecord::KpiTarget(target("NOPE", "", Some(1), 0)), T);
    assert!(message(&unknown.unwrap_err()).contains("validation.kpiUnknown"));
    let entity = s.save_setting(SettingRecord::KpiTarget(target("EBITDA", "ZZ", Some(1), 0)), T);
    assert!(message(&entity.unwrap_err()).contains("validation.entity"));
}

#[test]
fn the_programme_margin_is_read_by_entity_and_by_bu() {
    let mut s = open_demo(T).unwrap();
    let detail = s
        .kpi_detail(
            KpiDetailRequest {
                filters: request(),
                code: "PROGRAM_MARGIN".into(),
            },
            T,
        )
        .unwrap();
    assert_eq!(detail.unit, SectorKpiUnit::Percent);
    let entities: Vec<&str> = detail
        .rows
        .iter()
        .filter(|r| !r.is_bu)
        .map(|r| r.code.as_str())
        .collect();
    assert_eq!(entities, ["UA", "UB"]);
    // Every BU follows its entity, and the filières have their own margin.
    let mut current = "";
    for r in &detail.rows {
        if r.is_bu {
            assert_eq!(r.entity, current);
        } else {
            current = &r.code;
        }
    }
    let bus: Vec<&str> = detail
        .rows
        .iter()
        .filter(|r| r.is_bu)
        .map(|r| r.code.as_str())
        .collect();
    assert!(bus.contains(&"MED") && bus.contains(&"ING"));
    let margins: Vec<i64> = detail
        .rows
        .iter()
        .filter(|r| r.is_bu && r.code != "SC")
        .filter_map(|r| r.compare)
        .collect();
    assert!(margins.len() >= 3);
    assert!(margins.windows(2).any(|w| w[0] != w[1]));
    // An entity controller sees their own entity only.
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    let own = s
        .kpi_detail(
            KpiDetailRequest {
                filters: request(),
                code: "PROGRAM_MARGIN".into(),
            },
            T,
        )
        .unwrap();
    assert!(own.rows.iter().all(|r| r.entity == "UA"));
    // An unknown KPI is refused.
    assert!(own_detail_unknown(&mut s));
}

fn own_detail_unknown(s: &mut super::service::ProjectService) -> bool {
    s.kpi_detail(
        KpiDetailRequest {
            filters: request(),
            code: "NOPE".into(),
        },
        T,
    )
    .is_err()
}

#[test]
fn a_kpi_file_is_exported_previewed_and_imported_with_the_user_choices() {
    use super::settings::kpi_file::{KpiFile, KpiImportStatus};
    use super::settings::KpiGroup;
    let mut s = open_demo(T).unwrap();
    let formula = r#"SAFE_DIV(GRP("VACATIONS"), GRP("PEDAGOGICAL_COST"))"#;
    s.save_setting(SettingRecord::CustomKpi(custom("VAC_SHARE", formula)), T)
        .unwrap();
    // The export carries the KPI and the groups it reads.
    let file = s.kpi_export(T).unwrap();
    assert_eq!(file.format, "consolida-kpi");
    assert_eq!(file.kpis.len(), 1);
    let groups: Vec<&str> = file.groups.iter().map(|g| g.code.as_str()).collect();
    assert_eq!(groups, ["PEDAGOGICAL_COST", "VACATIONS"]);
    let text = serde_json::to_string(&file).unwrap();
    let preview = s.kpi_import_preview(&text, T).unwrap();
    assert!(preview.items.iter().all(|i| i.status == KpiImportStatus::Same));

    // A changed label, a new group and a KPI reading it, an invalid KPI.
    let mut changed: KpiFile = file.clone();
    changed.kpis[0].label_fr = "Part des vacations (v2)".into();
    changed.groups.push(KpiGroup {
        code: "TEACHERS".into(),
        label_fr: "Enseignants".into(),
        label_en: "Teachers".into(),
        members: vec!["6171".into()],
    });
    changed.kpis.push(custom(
        "TEACHERS_STUDENT",
        r#"SAFE_DIV(GRP("TEACHERS"), AVG(DRV("STUDENTS")))"#,
    ));
    changed.kpis.push(custom("BROKEN", r#"GRP("NOPE")"#));
    let text = serde_json::to_string(&changed).unwrap();
    let preview = s.kpi_import_preview(&text, T).unwrap();
    let status = |code: &str| preview.items.iter().find(|i| i.code == code).unwrap().clone();
    assert_eq!(status("VAC_SHARE").status, KpiImportStatus::Different);
    assert_eq!(status("TEACHERS").status, KpiImportStatus::New);
    assert_eq!(status("TEACHERS_STUDENT").status, KpiImportStatus::New);
    let broken = status("BROKEN");
    assert_eq!(broken.status, KpiImportStatus::Invalid);
    assert!(broken.formula_error.is_some_and(|e| e.detail.contains("NOPE")));

    // Kept as in the project unless chosen.
    let report = s.kpi_import_apply(&text, &[], T).unwrap();
    assert_eq!((report.added, report.replaced, report.invalid), (2, 0, 1));
    let label = |s: &mut super::service::ProjectService| {
        s.settings(T)
            .unwrap()
            .settings
            .custom_kpis
            .iter()
            .find(|k| k.code == "VAC_SHARE")
            .unwrap()
            .label_fr
            .clone()
    };
    assert_eq!(label(&mut s), "Masse salariale par étudiant");
    let report = s.kpi_import_apply(&text, &["KPI:VAC_SHARE".into()], T).unwrap();
    assert_eq!((report.added, report.replaced), (0, 1));
    assert_eq!(label(&mut s), "Part des vacations (v2)");
    let report_kpi = s.kpi_report(request(), T).unwrap();
    assert!(find(&report_kpi, "HIGHER_EDUCATION", "TEACHERS_STUDENT")
        .compare
        .is_some());

    // A file that is not a KPI file; an entity controller cannot import.
    let bad = s.kpi_import_preview(r#"{"format":"x","version":1}"#, T).unwrap();
    assert_eq!(bad.error.as_deref(), Some("kpiFile.errors.format"));
    assert!(bad.items.is_empty());
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    assert!(s.kpi_import_preview(&text, T).is_err());
    assert_eq!(s.kpi_export(T).unwrap().kpis.len(), 2);
}
