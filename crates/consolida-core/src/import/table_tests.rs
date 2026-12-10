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

static NO_RECEIVABLES: std::sync::LazyLock<std::collections::HashSet<String>> =
    std::sync::LazyLock::new(std::collections::HashSet::new);

fn ctx(f: &Fixture) -> TableContext<'_> {
    TableContext {
        settings: &f.settings,
        entities: &f.entities,
        bus: &f.bus,
        currency: "MAD",
        register: &[],
        planned: &[],
        receivables: &NO_RECEIVABLES,
        participations: &[],
        ifrs_keys: &NO_RECEIVABLES,
        editable: None,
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

#[test]
fn a_register_of_fixed_assets_with_french_headers() {
    let f = fixture();
    let g = grid(&[
        &["Registre des immobilisations"],
        &[
            "Entité",
            "Code",
            "Désignation",
            "Compte",
            "Date de mise en service",
            "Valeur d'origine",
            "Durée (ans)",
            "Mode",
            "Date de cession",
            "Prix de cession",
        ],
        &[
            "ua",
            "B-01",
            "Bâtiment principal",
            "2321000000",
            "15/04/2020",
            "12 000 000,00",
            "25",
            "Linéaire",
            "",
            "",
        ],
        &[
            "UA",
            "V-01",
            "Véhicule",
            "2340",
            "2024-01-10",
            "350000",
            "5",
            "dégressif",
            "30/06/2026",
            "120 000",
        ],
        &[
            "UA", "T-01", "Terrain", "2311", "45000", "2000000", "", "", "", "",
        ],
        &[
            "UA",
            "X-01",
            "Mauvais",
            "2321",
            "2024-01-10",
            "1000",
            "2",
            "dégressif",
            "",
            "",
        ],
        &[
            "ZZ",
            "X-02",
            "Inconnue",
            "2321",
            "2024-01-10",
            "1000",
            "5",
            "",
            "",
            "",
        ],
    ]);
    let p = run(TableKind::Assets, &g, &f);
    assert_eq!(p.check.rows_read, 5);
    assert_eq!(p.check.errors, 2);
    assert!(p.check.blocking);
    let errors: Vec<_> = p.check.rows.iter().filter_map(|r| r.error.clone()).collect();
    assert_eq!(
        errors,
        vec!["assets.errors.declining", "import.issues.unknownEntity"]
    );
    let assets: Vec<_> = p
        .records
        .iter()
        .filter_map(|r| match r {
            TableRecord::Asset(a) => Some(a.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(assets.len(), 3);
    assert_eq!(assets[0].entity, "UA");
    assert_eq!(assets[0].account, "2321");
    assert_eq!(assets[0].in_service, "2020-04-15");
    assert_eq!(assets[0].cost, 1_200_000_000);
    assert_eq!(assets[0].life_months, 300);
    assert_eq!(assets[1].method, crate::assets::Method::Declining);
    assert_eq!(assets[1].disposal_date.as_deref(), Some("2026-06-30"));
    assert_eq!(assets[1].disposal_price, Some(12_000_000));
    // An Excel serial day, land not depreciated.
    assert_eq!(assets[2].in_service, "2023-03-15");
    assert_eq!(assets[2].method, crate::assets::Method::None);
}

#[test]
fn useful_lives_in_years_or_months() {
    assert_eq!(life_months("5"), Some(60));
    assert_eq!(life_months("5 ans"), Some(60));
    assert_eq!(life_months("2,5"), Some(30));
    assert_eq!(life_months("60 mois"), Some(60));
    assert_eq!(life_months("60 months"), Some(60));
    assert_eq!(life_months("3 years"), Some(36));
    assert_eq!(life_months("2,55"), None);
    assert_eq!(life_months("abc"), None);
}

#[test]
fn reads_a_customer_ledger_with_debit_and_credit() {
    let f = fixture();
    let g = grid(&[
        &[
            "Entité",
            "Code client",
            "Nom du client",
            "N° pièce",
            "Date pièce",
            "Échéance",
            "Débit",
            "Crédit",
            "Lettrage",
        ],
        &[
            "ua",
            "C001",
            "Client A",
            "FA-1",
            "15/01/2027",
            "14/02/2027",
            "1 200,00",
            "",
            "",
        ],
        &[
            "UA",
            "C001",
            "Client A",
            "RG-1",
            "2027-02-01",
            "",
            "",
            "1 000,00",
            "A",
        ],
        &[
            "UA",
            "C001",
            "Client A",
            "FA-1",
            "2027-01-15",
            "2027-03-14",
            "300",
            "",
            "",
        ],
        &["UA", "", "", "FA-2", "2027-01-15", "", "100", "", ""],
        &["UA", "C002", "", "FA-3", "pas une date", "", "100", "", ""],
        &["UA", "C003", "", "FA-4", "2027-01-15", "", "0", "", ""],
    ]);
    let cfg = analyze_table(TableKind::Receivables, &g);
    assert!(cfg.columns.iter().all(|c| c.field != TableField::Ignore));
    let p = prepare_table(&g, &cfg, &ctx(&f)).unwrap();
    assert_eq!(p.check.rows_read, 6);
    assert_eq!(p.check.created, 3, "{:?}", p.check.rows);
    assert_eq!(p.check.errors, 3);
    assert!(p.check.blocking);
    let errors: Vec<_> = p.check.rows.iter().filter_map(|r| r.error.clone()).collect();
    assert!(errors.contains(&"receivables.errors.customer".to_owned()));
    assert!(errors.contains(&"receivables.errors.date".to_owned()));
    assert!(errors.contains(&"receivables.errors.zero".to_owned()));
    let TableRecord::LedgerEntry { entity, name, entry } = &p.records[1] else {
        panic!("ledger entry expected");
    };
    assert_eq!(entity, "UA");
    assert_eq!(name, "Client A");
    assert_eq!(entry.amount, -100000);
    assert_eq!(entry.letter.as_deref(), Some("A"));
    assert_eq!(entry.date, "2027-02-01");
    assert_eq!(entry.row, 3);
}

#[test]
fn reads_an_aged_balance_and_checks_its_total() {
    let f = fixture();
    let g = grid(&[
        &[
            "Entité",
            "Client",
            "Date d'arrêté",
            "Non échu",
            "1-30 jours",
            "31-60",
            "61-90",
            "91-180",
            "181-360",
            "> 360",
            "Total",
        ],
        &[
            "UA",
            "C001",
            "31/03/2027",
            "100",
            "50",
            "",
            "",
            "",
            "",
            "10",
            "160",
        ],
        &["UA", "C002", "31/03/2027", "100", "", "", "", "", "", "", "90"],
    ]);
    let p = run(TableKind::AgedReceivables, &g, &f);
    assert_eq!(p.check.created, 1);
    assert_eq!(p.check.errors, 1);
    assert_eq!(p.check.rows[0].error.as_deref(), Some("receivables.errors.total"));
    let TableRecord::AgedLine { date, line, .. } = &p.records[0] else {
        panic!("aged line expected");
    };
    assert_eq!(date, "2027-03-31");
    assert_eq!(line.buckets, [10000, 5000, 0, 0, 0, 0, 1000]);
}

#[test]
fn a_ledger_without_amount_column_is_refused() {
    let f = fixture();
    let g = grid(&[&["Entité", "Client", "Date"], &["UA", "C1", "2027-01-01"]]);
    let cfg = analyze_table(TableKind::Receivables, &g);
    assert!(prepare_table(&g, &cfg, &ctx(&f)).is_err());
}

#[test]
fn participation_template_headers_are_all_recognised() {
    use TableField as F;
    let expected = [
        F::Holder,
        F::Subsidiary,
        F::Interest,
        F::Acquired,
        F::Control,
        F::Joint,
        F::Cost,
        F::Equity,
        F::GoodwillYears,
    ];
    for headers in [
        [
            "Société détentrice",
            "Filiale",
            "% d'intérêt",
            "Date d'acquisition",
            "% de contrôle",
            "Contrôle conjoint",
            "Coût des titres",
            "Capitaux propres à l'acquisition",
            "Durée d'amortissement de l'écart (ans)",
        ],
        [
            "Holder",
            "Subsidiary",
            "% interest",
            "Acquisition date",
            "% control",
            "Joint control",
            "Cost of shares",
            "Equity at acquisition",
            "Goodwill amortization (years)",
        ],
    ] {
        for (h, f) in headers.iter().zip(expected) {
            assert_eq!(recognise(TableKind::Participations, h), f, "{h}");
        }
    }
}
