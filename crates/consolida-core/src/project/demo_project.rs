//! Demo project (EX-F05): the fictitious « Groupe Atlas » with one user per
//! role. Demo passwords are public, so the demo uses light KDF parameters;
//! real projects always use `KdfParams::PRODUCTION`.

use super::memory::MemoryRepository;
use super::model::{BusinessUnit, Entity, ProjectMode, User};
use super::service::{NewProject, ProjectService, ServiceResult};
use super::settings::templates;
use super::settings::{
    Account, AllocationKey, AllocationTarget, Axis, AxisValue, CurrencyRate, EntityGroup, IcRule, KpiGroup,
    MappingRule, SettingRecord, Threshold, Version,
};
use crate::demo::data::{BuRole, BudgetType, Sector, BUS, ENTITIES, HOLDING_NAME};
use crate::security::crypto::KdfParams;
use crate::security::permissions::{Role, Scope};

/// Password of every demo account (shown on the login screen of the demo).
pub const DEMO_PASSWORD: &str = "Atlas-Demo-2026!";

/// Demo accounts: (login, display name, role, scoped entity).
pub const DEMO_USERS: [(&str, &str, Role, Option<&str>); 5] = [
    ("admin", "Administrateur groupe", Role::GroupAdmin, None),
    (
        "cg.groupe",
        "Contrôle de gestion groupe",
        Role::GroupController,
        None,
    ),
    (
        "ctrl.ua",
        "Contrôleur Université Atlas",
        Role::EntityController,
        Some("UA"),
    ),
    ("direction", "Direction générale", Role::Direction, None),
    ("auditeur", "Auditeur externe", Role::Auditor, None),
];

fn sector(s: Sector) -> &'static str {
    match s {
        Sector::HigherEducation => "HIGHER_EDUCATION",
        Sector::Health => "HEALTH",
        Sector::Holding => "HOLDING",
    }
}

/// Builds the demo project and opens a session for its administrator.
pub fn open_demo(now_ms: i64) -> ServiceResult<ProjectService> {
    let p = NewProject {
        holding_name: HOLDING_NAME.to_owned(),
        mode: ProjectMode::Full,
        currency: "MAD".into(),
        language: "fr".into(),
        admin_login: "admin".into(),
        admin_name: "Administrateur groupe".into(),
        password: DEMO_PASSWORD.into(),
    };
    let (mut service, _recovery) =
        ProjectService::create(Box::new(MemoryRepository::new()), p, KdfParams::TEST, now_ms)?;
    for e in &ENTITIES {
        service.save_entity(
            Entity {
                code: e.code.into(),
                name: e.name.into(),
                sector: sector(e.sector).into(),
                currency: "MAD".into(),
                fy_start_month: u32::from(e.fy_start_month),
                ownership_bps: e.ownership_bps as i32,
                in_scope_from: None,
                in_scope_to: None,
                active: true,
            },
            now_ms,
        )?;
    }
    for b in &BUS {
        service.save_business_unit(
            BusinessUnit {
                code: b.code.into(),
                name: b.name.into(),
                entity: b.entity.into(),
                budget_type: match b.budget_type {
                    BudgetType::Charges => "CHARGES",
                    BudgetType::Produits => "PRODUITS",
                    BudgetType::Mixte => "MIXTE",
                }
                .into(),
                role: if b.role == BuRole::Support {
                    "SUPPORT"
                } else {
                    "PRODUCTIVE"
                }
                .into(),
                owner: b.owner.into(),
                active: true,
            },
            now_ms,
        )?;
    }
    // Other accounts use the demo password without a forced change, so
    // that every role can be tried at once.
    for (login, name, role, entity) in DEMO_USERS.iter().skip(1) {
        let scope = match entity {
            Some(e) => Scope {
                all: false,
                entities: vec![(*e).to_owned()],
                bus: vec![],
            },
            None => Scope::all(),
        };
        service.create_user(
            super::service::NewUser {
                login: (*login).into(),
                display_name: (*name).into(),
                role: *role,
                scope,
                temporary_password: DEMO_PASSWORD.into(),
            },
            now_ms,
        )?;
        let repo = service.repository_mut();
        let mut users: Vec<User> = repo.users().unwrap_or_default();
        if let Some(u) = users.iter_mut().find(|u| u.login == *login) {
            u.must_change_password = false;
            let _ = repo.upsert_user(u);
        }
    }
    demo_settings(&mut service, now_ms)?;
    demo_facts(&mut service, now_ms)?;
    super::demo_positions::demo_positions(&mut service, now_ms)?;
    super::demo_assets::demo_assets(&mut service)?;
    super::demo_receivables::demo_receivables(&mut service)?;
    super::demo_ifrs::demo_ifrs(&mut service)?;
    demo_pedagogy(&mut service, now_ms)?;
    if let Some(mut meta) = service.repository_mut().meta().ok().flatten() {
        meta.demo = true;
        meta.setup_done = true;
        let _ = service.repository_mut().set_meta(&meta);
    }
    Ok(service)
}

/// Demo chart of accounts: the 20 posts of the generated data, grouped
/// under one level-1 post per management family.
/// (code, parent, label fr, label en, nature, family).
const DEMO_CHART: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("70", "", "Chiffre d'affaires", "Revenue", "PRODUIT", "REVENUE"),
    (
        "7111",
        "70",
        "Frais de scolarité",
        "Tuition fees",
        "PRODUIT",
        "REVENUE",
    ),
    (
        "7112",
        "70",
        "Frais d'inscription",
        "Registration fees",
        "PRODUIT",
        "REVENUE",
    ),
    (
        "7121",
        "70",
        "Prestations hospitalières",
        "Hospital services",
        "PRODUIT",
        "REVENUE",
    ),
    (
        "7122",
        "70",
        "Consultations et actes",
        "Consultations and procedures",
        "PRODUIT",
        "REVENUE",
    ),
    (
        "7127",
        "70",
        "Prestations intragroupe",
        "Intragroup services",
        "PRODUIT",
        "REVENUE",
    ),
    (
        "71",
        "",
        "Autres produits",
        "Other income",
        "PRODUIT",
        "OTHER_INCOME",
    ),
    (
        "7180",
        "71",
        "Autres produits d'exploitation",
        "Other operating income",
        "PRODUIT",
        "OTHER_INCOME",
    ),
    ("60", "", "Achats consommés", "Purchases", "CHARGE", "PURCHASES"),
    (
        "6121",
        "60",
        "Consommables médicaux",
        "Medical supplies",
        "CHARGE",
        "PURCHASES",
    ),
    (
        "6125",
        "60",
        "Fournitures pédagogiques",
        "Teaching supplies",
        "CHARGE",
        "PURCHASES",
    ),
    (
        "61",
        "",
        "Charges externes",
        "External expenses",
        "CHARGE",
        "EXTERNAL",
    ),
    ("6131", "61", "Loyers", "Rent", "CHARGE", "EXTERNAL"),
    (
        "6136",
        "61",
        "Honoraires vacataires",
        "Visiting lecturer fees",
        "CHARGE",
        "EXTERNAL",
    ),
    (
        "6137",
        "61",
        "Frais de gestion holding",
        "Holding management fees",
        "CHARGE",
        "EXTERNAL",
    ),
    (
        "6142",
        "61",
        "Maintenance et énergie",
        "Maintenance and energy",
        "CHARGE",
        "EXTERNAL",
    ),
    ("62", "", "Impôts et taxes", "Taxes and duties", "CHARGE", "TAXES"),
    (
        "6161",
        "62",
        "Impôts et taxes",
        "Taxes and duties",
        "CHARGE",
        "TAXES",
    ),
    (
        "63",
        "",
        "Charges de personnel",
        "Personnel expenses",
        "CHARGE",
        "PERSONNEL",
    ),
    (
        "6171",
        "63",
        "Rémunérations enseignants",
        "Teaching staff salaries",
        "CHARGE",
        "PERSONNEL",
    ),
    (
        "6172",
        "63",
        "Rémunérations soignants",
        "Nursing staff salaries",
        "CHARGE",
        "PERSONNEL",
    ),
    (
        "6174",
        "63",
        "Rémunérations administratives",
        "Administrative salaries",
        "CHARGE",
        "PERSONNEL",
    ),
    (
        "6176",
        "63",
        "Charges sociales",
        "Social charges",
        "CHARGE",
        "PERSONNEL",
    ),
    (
        "64",
        "",
        "Dotations aux amortissements",
        "Depreciation",
        "CHARGE",
        "DEPRECIATION",
    ),
    (
        "6193",
        "64",
        "Dotations aux amortissements",
        "Depreciation",
        "CHARGE",
        "DEPRECIATION",
    ),
    (
        "65",
        "",
        "Résultat financier",
        "Financial result",
        "CHARGE",
        "FINANCIAL",
    ),
    (
        "6311",
        "65",
        "Charges d'intérêts",
        "Interest expense",
        "CHARGE",
        "FINANCIAL",
    ),
    (
        "66",
        "",
        "Impôt sur les résultats",
        "Income tax",
        "CHARGE",
        "INCOME_TAX",
    ),
    (
        "6701",
        "66",
        "Impôt sur les sociétés",
        "Corporate income tax",
        "CHARGE",
        "INCOME_TAX",
    ),
];

fn target(bu: &str, share_bps: Option<i32>) -> AllocationTarget {
    AllocationTarget {
        bu: bu.into(),
        share_bps,
    }
}

fn demo_settings(service: &mut ProjectService, now_ms: i64) -> ServiceResult<()> {
    let mut records = Vec::new();
    // Drivers first: an account may refer to its driver (EX-A03).
    for d in templates::drivers(None) {
        records.push(SettingRecord::Driver(d));
    }
    for (i, &(code, parent, fr, en, nature, family)) in DEMO_CHART.iter().enumerate() {
        records.push(SettingRecord::Account(Account {
            code: code.into(),
            parent: (!parent.is_empty()).then(|| parent.into()),
            level: if parent.is_empty() { 1 } else { 2 },
            label_fr: fr.into(),
            label_en: en.into(),
            nature: nature.into(),
            family: family.into(),
            cgnc_ref: None,
            // Tuition fees vary with the headcount of the university BUs.
            driver: (code == "7111").then(|| "STUDENTS".into()),
            sort: i32::try_from(i + 1).unwrap_or(0) * 10,
        }));
    }
    let rule = |n: u32, entity: &str, kind: &str, on: &str, pattern: &str, account: &str| {
        SettingRecord::MappingRule(MappingRule {
            id: format!("{entity}-{n:03}"),
            entity: entity.into(),
            priority: n * 10,
            match_type: kind.into(),
            match_on: on.into(),
            pattern: pattern.into(),
            account: account.into(),
        })
    };
    records.extend([
        rule(1, "UA", "PREFIX", "CODE", "71110*", "7111"),
        rule(2, "UA", "PREFIX", "CODE", "71120*", "7112"),
        rule(3, "UA", "RANGE", "CODE", "617100-617199", "6171"),
        rule(4, "UA", "REGEX", "LABEL", "^(loyer|location)", "6131"),
        rule(1, "CC", "EXACT", "CODE", "712100", "7121"),
        rule(2, "CC", "PREFIX", "CODE", "7122*", "7122"),
    ]);
    records.push(SettingRecord::Threshold(Threshold {
        scope: "DEFAULT".into(),
        target: String::new(),
        pct_bps: 500,
        abs_cents: 5_000_000,
        logic: "AND".into(),
    }));
    records.push(SettingRecord::Threshold(Threshold {
        scope: "ACCOUNT".into(),
        target: "6171".into(),
        pct_bps: 300,
        abs_cents: 2_000_000,
        logic: "AND".into(),
    }));
    for (month, rate) in [
        ("09", "10.8412"),
        ("10", "10.8630"),
        ("11", "10.8275"),
        ("12", "10.8504"),
    ] {
        records.push(SettingRecord::Rate(CurrencyRate {
            from: "EUR".into(),
            to: "MAD".into(),
            period: format!("2026-{month}"),
            rate_type: "AVG".into(),
            rate: rate.into(),
        }));
    }
    records.push(SettingRecord::Rate(CurrencyRate {
        from: "EUR".into(),
        to: "MAD".into(),
        period: "2026-09".into(),
        rate_type: "BUDGET".into(),
        rate: "10.9000".into(),
    }));
    records.push(SettingRecord::AllocationKey(AllocationKey {
        code: "SIEGE".into(),
        name: "Frais du siège".into(),
        method: "REVENUE".into(),
        driver: None,
        source_bu: "SIE".into(),
        targets: ["SC", "MED", "PHA", "ING", "ARC", "COM", "HOS", "CON"]
            .iter()
            .map(|b| target(b, None))
            .collect(),
        cascade_order: 1,
        active: true,
    }));
    records.push(SettingRecord::AllocationKey(AllocationKey {
        code: "SC-UA".into(),
        name: "Services centraux de l'université".into(),
        method: "DRIVER".into(),
        driver: Some("STUDENTS".into()),
        source_bu: "SC".into(),
        targets: vec![target("MED", None), target("PHA", None), target("ING", None)],
        cascade_order: 2,
        active: true,
    }));
    for entity in ["UA", "UB", "CC"] {
        records.push(SettingRecord::IcRule(IcRule {
            entity: entity.into(),
            account: "6137".into(),
            partner: Some("HO".into()),
        }));
    }
    records.push(SettingRecord::IcRule(IcRule {
        entity: "HO".into(),
        account: "7127".into(),
        partner: None,
    }));
    records.push(SettingRecord::Axis(Axis {
        code: "ACTIVITE".into(),
        name: "Activité groupe".into(),
        values: [
            ("HEALTH_TRAINING", "Formation santé"),
            ("ENGINEERING_BUSINESS", "Ingénierie et business"),
            ("CARE", "Soins"),
            ("SUPPORT", "Support"),
        ]
        .iter()
        .map(|(c, l)| AxisValue {
            code: (*c).into(),
            label: (*l).into(),
        })
        .collect(),
        assignments: BUS
            .iter()
            .map(|b| (b.code.to_owned(), b.activity.to_owned()))
            .collect(),
    }));
    records.push(SettingRecord::Group(EntityGroup {
        code: "POLE-SANTE".into(),
        name: "Pôle Santé".into(),
        members: vec!["UA".into(), "CC".into()],
    }));
    records.push(SettingRecord::Group(EntityGroup {
        code: "POLE-EDU".into(),
        name: "Pôle Enseignement".into(),
        members: vec!["UA".into(), "UB".into()],
    }));
    // Account groups of the KPI library, set for the demo chart.
    for g in &crate::consolidation::dashboard::DEFAULT_GROUPS {
        let members: &[&str] = match g.code {
            "TUITION" => &["7111"],
            "PEDAGOGICAL_COST" => &["6171", "6136"],
            "VACATIONS" => &["6136"],
            "MEDICAL_CONSUMABLES" => &["6121"],
            "NURSING_PAYROLL" => &["6172"],
            "CARE_REVENUE" => &["7122"],
            _ => g.members,
        };
        records.push(SettingRecord::KpiGroup(KpiGroup {
            code: g.code.into(),
            label_fr: g.label_fr.into(),
            label_en: g.label_en.into(),
            members: members.iter().map(|m| (*m).to_owned()).collect(),
        }));
    }
    for (code, kind, label) in [
        ("B2027", "BUDGET_INITIAL", "Budget initial 2027"),
        ("R2027", "REALISE", "Réalisé 2027"),
        ("A2027", "ATTERRISSAGE", "Atterrissage 2027"),
        ("R2026", "REALISE", "Réalisé 2026"),
    ] {
        records.push(SettingRecord::Version(Version {
            code: code.into(),
            kind: kind.into(),
            label: label.into(),
            fiscal_year: if code == "R2026" { 2026 } else { 2027 },
            locked: false,
            fx_rate_type: None,
            reference: None,
            statuses: Default::default(),
        }));
    }
    for record in records {
        service.save_setting(record, now_ms)?;
    }
    Ok(())
}

/// Amounts and drivers of the demo cube, written as one batch per version
/// (« Données de démonstration »), so that the consolidation engine runs
/// on the same figures as the mock-up.
fn demo_facts(service: &mut ProjectService, now_ms: i64) -> ServiceResult<()> {
    use super::data::{BatchSummary, ImportBatch, NewFact};
    use crate::demo::data::{ACCOUNTS, CLINIC_BEDS, PATIENT_DAYS_ACTUAL, PATIENT_DAYS_BUDGET, STUDENTS};
    use crate::demo::facts::{Cube, Line, Version as DemoVersion, CURRENT_FY, LAST_ACTUAL_MONTH, PRIOR_FY};
    use crate::demo::views::period;

    let cube = Cube::generate();
    let at = super::time::iso8601(now_ms);
    let batch = |kind: &str, label: &str, version: &str, facts: &[NewFact]| ImportBatch {
        id: 0,
        kind: kind.into(),
        file_name: label.into(),
        file_sha256: String::new(),
        sheet: String::new(),
        mode: "ADD".into(),
        rows_read: facts.len() as u32,
        facts: facts.len() as u32,
        status: "ACTIVE".into(),
        created_at: at.clone(),
        created_by: "admin".into(),
        cancelled_at: None,
        cancelled_by: None,
        summary: BatchSummary {
            versions: vec![version.into()],
            total_cents: facts.iter().map(|f| f.cents).sum(),
            ..BatchSummary::default()
        },
    };
    let targets = [
        ("B2027", DemoVersion::Budget, CURRENT_FY),
        ("R2027", DemoVersion::Actual, CURRENT_FY),
        ("R2026", DemoVersion::Actual, PRIOR_FY),
    ];
    for (code, version, fy) in targets {
        let mut facts = Vec::new();
        for f in cube
            .facts
            .iter()
            .filter(|f| !f.elimination && f.version == version && f.fy == fy)
        {
            let Line::Account(a) = f.line else { continue };
            let (Some(account), Some(bu)) = (ACCOUNTS.get(a), BUS.get(f.bu)) else {
                continue;
            };
            // The cube is signed by impact; files carry charges as positive.
            let cents = if account.family.is_income() {
                f.cents
            } else {
                -f.cents
            };
            facts.push(NewFact {
                version: code.into(),
                entity: bu.entity.into(),
                bu: bu.code.into(),
                account: Some(account.code.into()),
                period: period(f.fy, f.month),
                cents,
                partner: f.partner.and_then(|p| ENTITIES.get(p)).map(|e| e.code.to_owned()),
                source_code: account.code.into(),
                source_label: DEMO_CHART
                    .iter()
                    .find(|c| c.0 == account.code)
                    .map_or("", |c| c.2)
                    .into(),
                row: facts.len() as u32 + 2,
            });
        }
        let b = batch("AMOUNTS", "Données de démonstration (fictives)", code, &facts);
        service
            .repository_mut()
            .insert_import(&b, &facts, &[])
            .map_err(super::service::store_error)?;
    }
    // Headcount of the university BUs (driver STUDENTS, a level).
    for (code, actual) in [("B2027", false), ("R2027", true)] {
        let mut facts = Vec::new();
        for month in 0..12u8 {
            if actual && month > LAST_ACTUAL_MONTH {
                continue;
            }
            for &(bu, budget, real) in &STUDENTS {
                let entity = BUS.iter().find(|b| b.code == bu).map_or("", |b| b.entity);
                facts.push(NewFact {
                    version: code.into(),
                    entity: entity.into(),
                    bu: bu.into(),
                    account: Some("STUDENTS".into()),
                    period: period(CURRENT_FY, month),
                    cents: if actual { real } else { budget } * 100,
                    partner: None,
                    source_code: "STUDENTS".into(),
                    source_label: "Effectif étudiants".into(),
                    row: facts.len() as u32 + 2,
                });
            }
        }
        // Teaching hours (≈ 1,5 h per budgeted student, 1,4 h actual) and
        // clinic activity: beds, patient days, admissions (fictitious).
        let mut push = |entity: &str, bu: &str, driver: &str, label: &str, month: u8, qty: i64| {
            facts.push(NewFact {
                version: code.into(),
                entity: entity.into(),
                bu: bu.into(),
                account: Some(driver.into()),
                period: period(CURRENT_FY, month),
                cents: qty * 100,
                partner: None,
                source_code: driver.into(),
                source_label: label.into(),
                row: facts.len() as u32 + 2,
            });
        };
        for month in 0..12u8 {
            if actual && month > LAST_ACTUAL_MONTH {
                continue;
            }
            for &(bu, budget, real) in &STUDENTS {
                let entity = BUS.iter().find(|b| b.code == bu).map_or("", |b| b.entity);
                let hours = if actual { real * 14 / 10 } else { budget * 15 / 10 };
                push(entity, bu, "TEACHING_HOURS", "Heures dispensées", month, hours);
            }
            let (days, admissions) = if actual {
                (PATIENT_DAYS_ACTUAL / 7, 640)
            } else {
                (PATIENT_DAYS_BUDGET / 7, 620)
            };
            push("CC", "HOS", "BEDS", "Lits", month, CLINIC_BEDS);
            push("CC", "HOS", "PATIENT_DAYS", "Journées", month, days);
            push("CC", "HOS", "ADMISSIONS", "Admissions", month, admissions);
        }
        let b = batch("DRIVERS", "Inducteurs de démonstration (fictifs)", code, &facts);
        service
            .repository_mut()
            .insert_import(&b, &facts, &[])
            .map_err(super::service::store_error)?;
    }
    Ok(())
}

/// Generated pedagogical workbooks (one per method), as if imported.
fn demo_pedagogy(service: &mut ProjectService, now_ms: i64) -> ServiceResult<()> {
    use super::service::PedagogyRecord;
    use crate::demo::pedagogy_models::{nominative, statistical};
    use crate::pedagogy::workbook::WorkbookKind;
    let at = super::time::iso8601(now_ms);
    let mut record = PedagogyRecord {
        kind: WorkbookKind::Statistical,
        file_name: "Budget_pedagogique_Sante_demo.xlsx".to_owned(),
        imported_at: at.clone(),
        author: "admin".to_owned(),
        stat: Some(statistical()),
        nominal: None,
        concordance: None,
        bridge: None,
        edited: None,
    };
    // Fictitious tuition fees, so that the demo shows a margin by program:
    // Médecine covers its cost, Pharmacie does not (v1.1 alerts centre).
    let mut bridge = service.proposed_bridge(&record)?;
    for fee in &mut bridge.tuition {
        fee.cents = if fee.program == "Médecine" {
            400_000
        } else {
            340_000
        };
    }
    record.bridge = Some(bridge);
    service.store_pedagogy(&record)?;
    service.store_pedagogy(&PedagogyRecord {
        kind: WorkbookKind::Nominative,
        file_name: "Budget_pedagogique_Architecture_demo.xlsx".to_owned(),
        imported_at: at,
        author: "admin".to_owned(),
        stat: None,
        nominal: Some(nominative()),
        concordance: None,
        bridge: None,
        edited: None,
    })
}
