use super::*;

fn grid(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|r| r.iter().map(|s| (*s).to_owned()).collect())
        .collect()
}

fn entity(code: &str) -> Entity {
    Entity {
        code: code.into(),
        name: format!("Entité {code}"),
        sector: "HEALTH".into(),
        currency: "MAD".into(),
        fy_start_month: 1,
        ownership_bps: 10_000,
        in_scope_from: None,
        in_scope_to: None,
        active: true,
    }
}

struct Fixture {
    settings: ProjectSettings,
    entities: Vec<Entity>,
    bus: Vec<BusinessUnit>,
}

fn fixture() -> Fixture {
    Fixture {
        settings: ProjectSettings::default(),
        entities: vec![entity("UA")],
        bus: vec![BusinessUnit {
            code: "MED".into(),
            name: "Médecine".into(),
            entity: "UA".into(),
            budget_type: "MIXTE".into(),
            role: "PRODUCTIVE".into(),
            owner: String::new(),
            active: true,
        }],
    }
}

fn ctx(f: &Fixture) -> TableContext<'_> {
    TableContext {
        settings: &f.settings,
        entities: &f.entities,
        bus: &f.bus,
        currency: "MAD",
    }
}

fn run(kind: TableKind, g: &[Vec<String>], f: &Fixture) -> TablePrepared {
    let cfg = analyze_table(kind, g);
    prepare_table(g, &cfg, &ctx(f)).unwrap()
}

#[test]
fn rates_with_french_headers_and_labels() {
    let f = fixture();
    let g = grid(&[
        &["Taux de change 2027", "", "", ""],
        &["Devise", "Période", "Type de taux", "Taux"],
        &["EUR", "07/2026", "Moyen", "10,8512"],
        &["usd", "juil-26", "Clôture", "9,95"],
        &["", "", "", ""],
    ]);
    let cfg = analyze_table(TableKind::Rates, &g);
    assert_eq!(cfg.header_row, 2);
    let p = prepare_table(&g, &cfg, &ctx(&f)).unwrap();
    assert!(!p.check.blocking, "{:?}", p.check.rows);
    assert_eq!((p.check.rows_read, p.check.created), (2, 2));
    assert_eq!(
        p.records[0],
        TableRecord::Rate(CurrencyRate {
            from: "EUR".into(),
            to: "MAD".into(),
            period: "2026-07".into(),
            rate_type: "AVG".into(),
            rate: "10.8512".into(),
        })
    );
}

#[test]
fn a_rate_without_year_or_with_a_bad_value_is_refused() {
    let f = fixture();
    let g = grid(&[
        &["Devise", "Mois", "Taux"],
        &["EUR", "Juil", "10,8"],
        &["EUR", "2026-08", "abc"],
    ]);
    let p = run(TableKind::Rates, &g, &f);
    assert!(p.check.blocking);
    let keys: Vec<_> = p.check.rows.iter().filter_map(|r| r.error.as_deref()).collect();
    assert_eq!(keys, vec!["import.table.periodNoYear", "validation.rate"]);
}

#[test]
fn entities_are_created_or_updated_keeping_what_the_file_omits() {
    let f = fixture();
    let g = grid(&[
        &["Code", "Nom", "Secteur", "Début d'exercice", "Détention"],
        &["ua", "Université Atlas", "", "", "75,5 %"],
        &["CN", "Clinique du Nord", "Santé", "juillet", ""],
        &["CN", "Doublon", "", "", ""],
    ]);
    let p = run(TableKind::Entities, &g, &f);
    assert_eq!((p.check.created, p.check.updated, p.check.errors), (1, 1, 1));
    let TableRecord::Entity(ua) = &p.records[0] else {
        panic!()
    };
    // Kept from the existing entity: sector and fiscal start.
    assert_eq!(
        (ua.sector.as_str(), ua.fy_start_month, ua.ownership_bps),
        ("HEALTH", 1, 7_550)
    );
    let TableRecord::Entity(cn) = &p.records[1] else {
        panic!()
    };
    assert_eq!(
        (cn.sector.as_str(), cn.fy_start_month, cn.currency.as_str()),
        ("HEALTH", 7, "MAD")
    );
    assert_eq!(p.check.rows[0].error.as_deref(), Some("import.table.duplicate"));
}

#[test]
fn business_units_need_a_known_entity_and_cannot_move() {
    let f = fixture();
    let g = grid(&[
        &["Code BU", "Libellé", "Entité", "Type de budget", "Rôle"],
        &["PHA", "Pharmacie", "UA", "Charges", "Support"],
        &["MED", "Médecine", "XX", "", ""],
    ]);
    let p = run(TableKind::Bus, &g, &f);
    assert_eq!(p.check.created, 1);
    let TableRecord::Bu(pha) = &p.records[0] else {
        panic!()
    };
    assert_eq!(
        (pha.budget_type.as_str(), pha.role.as_str()),
        ("CHARGES", "SUPPORT")
    );
    assert_eq!(
        p.check.rows[0].error.as_deref(),
        Some("import.issues.unknownEntity")
    );

    let mut f2 = fixture();
    f2.entities.push(entity("CN"));
    let g2 = grid(&[&["Code BU", "Libellé", "Entité"], &["MED", "Médecine", "CN"]]);
    let p2 = run(TableKind::Bus, &g2, &f2);
    assert_eq!(p2.check.rows[0].error.as_deref(), Some("import.table.buMoved"));
}

#[test]
fn a_sheet_without_the_required_columns_is_a_configuration_error() {
    let f = fixture();
    let g = grid(&[&["Devise", "Taux"], &["EUR", "10"]]);
    let cfg = analyze_table(TableKind::Rates, &g);
    assert_eq!(
        prepare_table(&g, &cfg, &ctx(&f)).err(),
        Some("import.table.missingField")
    );
}
