use super::*;
use crate::import::{analyze, ColumnSpec};
use crate::project::settings::{MappingRule, Version};

fn entity(code: &str, name: &str) -> Entity {
    Entity {
        code: code.into(),
        name: name.into(),
        sector: "HIGHER_EDUCATION".into(),
        currency: "MAD".into(),
        fy_start_month: 1,
        ownership_bps: 10_000,
        in_scope_from: None,
        in_scope_to: None,
        active: true,
    }
}

fn bu(code: &str, entity: &str, budget_type: &str) -> BusinessUnit {
    BusinessUnit {
        code: code.into(),
        name: format!("BU {code}"),
        entity: entity.into(),
        budget_type: budget_type.into(),
        role: "PRODUCTIVE".into(),
        owner: String::new(),
        active: true,
    }
}

fn account(code: &str, label: &str, nature: &str) -> Account {
    Account {
        code: code.into(),
        parent: None,
        level: 1,
        label_fr: label.into(),
        label_en: label.into(),
        nature: nature.into(),
        family: "EXTERNAL".into(),
        cgnc_ref: None,
        driver: None,
        sort: 0,
    }
}

struct Fixture {
    settings: ProjectSettings,
    entities: Vec<Entity>,
    bus: Vec<BusinessUnit>,
}

fn fixture() -> Fixture {
    let settings = ProjectSettings {
        accounts: vec![
            account("6131", "Loyers", "CHARGE"),
            account("6171", "Salaires", "CHARGE"),
            account("7124", "Frais de scolarité", "PRODUIT"),
        ],
        mapping_rules: vec![MappingRule {
            id: "UA-001".into(),
            entity: "UA".into(),
            priority: 1,
            match_type: "PREFIX".into(),
            match_on: "CODE".into(),
            pattern: "6131".into(),
            account: "6131".into(),
        }],
        versions: vec![Version {
            code: "B2027".into(),
            kind: "BUDGET_INITIAL".into(),
            label: "Budget 2027".into(),
            fiscal_year: 2027,
            locked: false,
            fx_rate_type: None,
            reference: None,
            statuses: Default::default(),
        }],
        ..ProjectSettings::default()
    };
    Fixture {
        settings,
        entities: vec![entity("UA", "Université Atlas"), entity("CC", "Clinique Côte")],
        bus: vec![
            bu("MED", "UA", "CHARGES"),
            bu("ADM", "UA", "MIXTE"),
            bu("URG", "CC", "MIXTE"),
        ],
    }
}

fn ctx<'a>(f: &'a Fixture, policy: &'a str) -> ImportContext<'a> {
    ImportContext {
        settings: &f.settings,
        entities: &f.entities,
        bus: &f.bus,
        unmapped_policy: policy,
    }
}

fn grid(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|r| r.iter().map(|s| (*s).to_owned()).collect())
        .collect()
}

/// Configuration from the detected layout, with a fixed context.
fn config(g: &[Vec<String>], entity: Option<&str>, bu: Option<&str>) -> ImportConfig {
    let a = analyze(g);
    ImportConfig {
        target: Default::default(),
        header_row: a.header_row,
        first_row: a.first_row,
        last_row: a.last_row,
        columns: a.columns,
        start_period: "2027-01".into(),
        entity: entity.map(Into::into),
        bu: bu.map(Into::into),
        version: Some("B2027".into()),
    }
}

fn keys(p: &Prepared) -> Vec<&str> {
    p.check.counts.iter().map(|c| c.key.as_str()).collect()
}

#[test]
fn months_in_columns_with_moroccan_numbers_and_a_total_row() {
    let f = fixture();
    let g = grid(&[
        &["Budget 2027", "", "", ""],
        &["Compte", "Libellé", "Janv", "Févr", "Total"],
        &["613100", "Loyers siège", "10 000,00", "(1 000)", "9 000"],
        &["6171", "Salaires", "5 000 DH", "5 000,50", ""],
        &["", "", "", "", ""],
        &["TOTAL", "", "15 000", "4 000,50", ""],
    ]);
    let p = prepare(&g, &config(&g, Some("UA"), Some("ADM")), &ctx(&f, "BLOCK")).unwrap();
    assert!(!p.check.blocking, "{:?}", p.check.issues);
    assert_eq!(p.records.len(), 4);
    assert_eq!(p.check.rows_read, 2);
    assert_eq!(p.check.rows_ignored, 2);
    // 613100 → rule « 6131 » ; 6171 → identical group code.
    let rent: Vec<_> = p
        .records
        .iter()
        .filter(|r| r.account.as_deref() == Some("6131"))
        .collect();
    assert_eq!(
        rent.iter().map(|r| r.cents).collect::<Vec<_>>(),
        [1_000_000, -100_000]
    );
    assert_eq!(rent[0].period, "2027-01");
    assert_eq!(rent[0].row, 3);
    assert_eq!(p.check.file_total, Some(1_900_050));
    assert_eq!(p.check.imported_total, 1_900_050);
    assert_eq!(p.check.preview.periods, ["2027-01", "2027-02"]);
    assert_eq!(p.check.preview.total, 1_900_050);
    assert_eq!(p.check.preview.totals, [1_500_000, 400_050]);
}

#[test]
fn unmapped_lines_block_or_go_to_classify_with_suggestions() {
    let f = fixture();
    let g = grid(&[
        &["Compte", "Libellé", "Mars"],
        &["999000", "Salaires et traitements", "100"],
    ]);
    let cfg = config(&g, Some("UA"), Some("ADM"));
    let p = prepare(&g, &cfg, &ctx(&f, "BLOCK")).unwrap();
    assert!(p.check.blocking);
    assert_eq!(keys(&p), ["import.issues.unmapped"]);
    let line = &p.check.unmapped[0];
    assert_eq!((line.code.as_str(), line.rows, line.cents), ("999000", 1, 10_000));
    assert_eq!(line.suggestions[0].account, "6171");

    // A parent account (a subtotal) is never suggested, even when its label
    // matches better than the leaves.
    let mut f2 = fixture();
    f2.settings
        .accounts
        .push(account("617", "Salaires et traitements", "CHARGE"));
    if let Some(a) = f2.settings.accounts.iter_mut().find(|a| a.code == "6171") {
        a.parent = Some("617".into());
    }
    let p2 = prepare(&g, &cfg, &ctx(&f2, "BLOCK")).unwrap();
    assert!(p2.check.unmapped[0]
        .suggestions
        .iter()
        .all(|s| s.account != "617"));
    assert_eq!(p2.check.unmapped[0].suggestions[0].account, "6171");

    let p = prepare(&g, &cfg, &ctx(&f, "TO_CLASSIFY")).unwrap();
    assert!(!p.check.blocking);
    assert_eq!(p.records[0].account, None);
    assert_eq!(p.check.preview.rows[0].account, "");
}

#[test]
fn period_column_with_entity_and_bu_columns() {
    let f = fixture();
    let g = grid(&[
        &["Entité", "BU", "Compte", "Mois", "Montant", "Partenaire"],
        &["Université Atlas", "med", "6131", "01/2027", "1 500,00", ""],
        &["UA", "URG", "6131", "02/2027", "1", ""],
        &["UA", "ADM", "6131", "13/2027", "1", ""],
        &["UA", "ADM", "6131", "03/2027", "abc", "CC"],
        &["UA", "ADM", "7124", "04/2027", "200", "CC"],
        &["XX", "ADM", "6131", "05/2027", "1", ""],
    ]);
    let p = prepare(&g, &config(&g, None, None), &ctx(&f, "BLOCK")).unwrap();
    assert_eq!(p.records.len(), 2);
    assert_eq!(
        (p.records[0].entity.as_str(), p.records[0].bu.as_str()),
        ("UA", "MED")
    );
    assert_eq!(p.records[1].partner.as_deref(), Some("CC"));
    let mut k = keys(&p);
    k.sort_unstable();
    assert_eq!(
        k,
        [
            "import.issues.badPeriod",
            "import.issues.buOtherEntity",
            "import.issues.notANumber",
            "import.issues.unknownEntity"
        ]
    );
    assert!(p.check.blocking);
}

#[test]
fn quarters_are_spread_to_the_cent_and_warnings_do_not_block() {
    let f = fixture();
    let g = grid(&[
        &["Compte", "T1", "Janv 2028"],
        &["7124", "100,00", "5"],
        &["7124", "0,01", ""],
    ]);
    let p = prepare(&g, &config(&g, Some("UA"), Some("MED")), &ctx(&f, "BLOCK")).unwrap();
    let q1: Vec<i64> = p
        .records
        .iter()
        .filter(|r| r.row == 2 && r.period.as_str() < "2028")
        .map(|r| r.cents)
        .collect();
    assert_eq!(q1.iter().sum::<i64>(), 10_000);
    assert_eq!(q1.len(), 3);
    // 0,01 over three months: one cent in one month, nothing elsewhere.
    assert_eq!(p.records.iter().filter(|r| r.row == 3).count(), 1);
    let mut k = keys(&p);
    k.sort_unstable();
    // Revenue in a CHARGES BU, January 2028 outside fiscal year 2027, and
    // the same account twice in the same months.
    assert_eq!(
        k,
        [
            "import.issues.buType",
            "import.issues.duplicate",
            "import.issues.outOfYear"
        ]
    );
    assert!(!p.check.blocking);
}

#[test]
fn months_in_rows_and_duplicates() {
    let f = fixture();
    let g = grid(&[
        &["Mois", "6131 Loyers", "6171 Salaires"],
        &["janv", "1 000", "2 000"],
        &["janv", "1 000", ""],
    ]);
    let p = prepare(&g, &config(&g, Some("UA"), Some("ADM")), &ctx(&f, "BLOCK")).unwrap();
    assert_eq!(p.records.len(), 3);
    assert_eq!(keys(&p), ["import.issues.duplicate"]);
    assert_eq!(p.check.preview.rows.len(), 2);
}

#[test]
fn formulas_are_kept_as_text_and_never_evaluated() {
    let f = fixture();
    let g = grid(&[
        &["Compte", "Libellé", "Janv"],
        &["6131", "=cmd|' /C calc'!A0", "=1+1"],
    ]);
    let p = prepare(&g, &config(&g, Some("UA"), Some("ADM")), &ctx(&f, "BLOCK")).unwrap();
    assert_eq!(keys(&p), ["import.issues.notANumber"]);
    assert_eq!(p.check.issues[0].value, "=1+1");
}

#[test]
fn configuration_mistakes_are_reported() {
    let f = fixture();
    let g = grid(&[&["Compte", "Janv"], &["6131", "1"]]);
    let mut cfg = config(&g, Some("UA"), Some("ADM"));
    cfg.version = None;
    assert_eq!(
        prepare(&g, &cfg, &ctx(&f, "BLOCK")),
        Err("import.config.noVersion")
    );
    cfg.version = Some("NOPE".into());
    assert_eq!(
        prepare(&g, &cfg, &ctx(&f, "BLOCK")),
        Err("import.config.unknownVersion")
    );
    cfg.version = Some("b2027".into());
    cfg.last_row = 99;
    assert_eq!(prepare(&g, &cfg, &ctx(&f, "BLOCK")), Err("import.config.zone"));
    cfg.last_row = 2;
    cfg.columns = vec![ColumnSpec {
        index: 0,
        header: "Compte".into(),
        field: Field::AccountCode,
        period: None,
    }];
    assert_eq!(
        prepare(&g, &cfg, &ctx(&f, "BLOCK")),
        Err("import.config.noAmount")
    );
}

#[test]
fn locked_versions_refuse_the_import() {
    let mut f = fixture();
    f.settings.versions[0].locked = true;
    let g = grid(&[&["Compte", "Janv"], &["6131", "1"]]);
    let p = prepare(&g, &config(&g, Some("UA"), Some("ADM")), &ctx(&f, "BLOCK")).unwrap();
    assert!(p.check.blocking);
    assert_eq!(keys(&p), ["import.issues.lockedVersion"]);
}

fn drivers_fixture() -> Fixture {
    use crate::project::settings::DriverUnit;
    let mut f = fixture();
    let unit = |code: &str, fr: &str, en: &str, agg: &str| DriverUnit {
        code: code.into(),
        label_fr: fr.into(),
        label_en: en.into(),
        unit: "u".into(),
        agg_mode: agg.into(),
        sector: None,
    };
    f.settings.drivers = vec![
        unit("STU", "Effectif étudiants", "Student headcount", "LAST"),
        unit("HRS", "Heures d'enseignement", "Teaching hours", "SUM"),
    ];
    f
}

fn driver_config(g: &[Vec<String>]) -> ImportConfig {
    ImportConfig {
        target: ImportTarget::Drivers,
        ..config(g, Some("UA"), Some("MED"))
    }
}

#[test]
fn drivers_are_matched_by_code_or_label_and_levels_are_not_split() {
    let f = drivers_fixture();
    let g = grid(&[
        &["Code", "Inducteur", "T1", "Févr"],
        &["STU", "", "1 200", ""],
        &["", "heures d'enseignement", "300,50", "100"],
    ]);
    let p = prepare(&g, &driver_config(&g), &ctx(&f, "TO_CLASSIFY")).unwrap();
    assert!(!p.check.blocking, "{:?}", p.check.issues);
    // Headcount (LAST): each month of the quarter carries 1 200.
    let stu: Vec<i64> = p
        .records
        .iter()
        .filter(|r| r.account.as_deref() == Some("STU"))
        .map(|r| r.cents)
        .collect();
    assert_eq!(stu, vec![120_000; 3]);
    // Hours (SUM): 300,50 h spread over 3 months, to the hundredth.
    let hrs: i64 = p
        .records
        .iter()
        .filter(|r| r.account.as_deref() == Some("HRS") && r.row == 3)
        .map(|r| r.cents)
        .sum();
    assert_eq!(hrs, 30_050 + 10_000);
    assert_eq!(p.check.preview.rows[0].account, "STU");
    assert_eq!(p.check.preview.rows[0].label_fr, "Effectif étudiants");
}

#[test]
fn an_unknown_driver_always_blocks_with_suggestions() {
    let f = drivers_fixture();
    let g = grid(&[
        &["Code", "Inducteur", "Janv"],
        &["X1", "Effectifs étudiants", "10"],
    ]);
    let p = prepare(&g, &driver_config(&g), &ctx(&f, "TO_CLASSIFY")).unwrap();
    assert!(p.check.blocking);
    assert_eq!(keys(&p), vec!["import.issues.unknownDriver"]);
    assert_eq!(p.check.unmapped[0].suggestions[0].account, "STU");
}

/// Sum of the facts of a group account (all months).
fn account_total(p: &Prepared, account: Option<&str>) -> i64 {
    p.records
        .iter()
        .filter(|r| r.account.as_deref() == account)
        .map(|r| r.cents)
        .sum()
}

#[test]
fn a_trial_balance_is_signed_by_nature_and_keeps_balance_sheet_positions() {
    let f = fixture();
    let g = grid(&[
        &["UPM_PEDAGOGIQUE", "", "", ""],
        &["", "", "", ""],
        &["", "", "2025-2026", "2025-2026"],
        &["COMPTE", "LIBELLE", "DEBIT", "CREDIT"],
        &["1111000000", "Capital social", "", "5000000"],
        &["2332000000", "Matériel et outillage", "43853875.89", ""],
        &["613100", "Loyers", "1 000", "200"],
        &["6171", "Salaires", "300", ""],
        &["7124", "Frais de scolarité", "100", "5 000"],
        &["6999", "Charges diverses", "50", ""],
        &["7999", "Produits divers", "", "70"],
        &["8800", "Résultat", "12", ""],
        &["TOTAL", "", "43858337.89", "5005270"],
    ]);
    let a = analyze(&g);
    assert_eq!(a.header_row, 4);
    let fields: Vec<_> = a.columns.iter().map(|c| c.field).collect();
    assert_eq!(
        fields,
        [
            Field::AccountCode,
            Field::AccountLabel,
            Field::Debit,
            Field::Credit
        ]
    );
    // No period column: the balance covers the fiscal year.
    assert_eq!(a.columns[2].period, Some(Label::Year));
    assert_eq!(a.columns[3].period, Some(Label::Year));

    let p = prepare(&g, &config(&g, Some("UA"), Some("ADM")), &ctx(&f, "TO_CLASSIFY")).unwrap();
    assert!(!p.check.blocking, "{:?}", p.check.issues);
    // Charge: debit − credit; product: credit − debit.
    assert_eq!(account_total(&p, Some("6131")), 80_000);
    assert_eq!(account_total(&p, Some("6171")), 30_000);
    assert_eq!(account_total(&p, Some("7124")), 490_000);
    // Not mapped yet: the class gives the sense (7: product).
    assert_eq!(account_total(&p, None), 5_000 + 7_000 + 1_200);
    let unmapped: Vec<_> = p
        .check
        .unmapped
        .iter()
        .map(|u| (u.code.as_str(), u.cents))
        .collect();
    assert_eq!(unmapped, [("6999", 5_000), ("7999", 7_000), ("8800", 1_200)]);
    // The two balance-sheet rows are kept as positions (debit − credit, at
    // the last month); the total row is left aside, without a total
    // mismatch (a trial balance totals debits and credits).
    let positions: Vec<_> = p
        .positions
        .iter()
        .map(|r| (r.source_code.as_str(), r.cents, r.row))
        .collect();
    assert_eq!(
        positions,
        [("1111000000", -500_000_000, 5), ("2332000000", 4_385_387_589, 6)]
    );
    let last = p.positions[0].period.clone();
    assert!(p.positions.iter().all(|r| r.period == last));
    assert!(p.records.iter().all(|r| r.period <= last));
    assert_eq!(p.check.positions, 2);
    assert_eq!(p.check.rows_read, 8);
    assert_eq!(p.check.rows_ignored, 1);
    assert_eq!(p.check.file_total, None);
    assert!(keys(&p).contains(&"import.issues.balanceSheetKept"));
    assert!(!keys(&p).contains(&"import.issues.totalMismatch"));
    // One fact per row and month: debit and credit are netted.
    let rent: Vec<_> = p
        .records
        .iter()
        .filter(|r| r.account.as_deref() == Some("6131"))
        .collect();
    assert_eq!(rent.len(), 12);
    assert!(rent.iter().all(|r| r.row == 7));
    // The sum of the parts equals the total to the cent.
    assert_eq!(p.check.imported_total, 80_000 + 30_000 + 490_000 + 13_200);
    assert_eq!(p.check.preview.total, p.check.imported_total);
}

#[test]
fn a_mapped_account_takes_the_sense_of_its_group_nature() {
    let mut f = fixture();
    // A 7xxx source account mapped to a charge (e.g. a refund booked as a
    // product locally) follows the group nature: debit − credit.
    f.settings.mapping_rules.push(MappingRule {
        id: "UA-002".into(),
        entity: "UA".into(),
        priority: 2,
        match_type: "EXACT".into(),
        match_on: "CODE".into(),
        pattern: "7190".into(),
        account: "6171".into(),
    });
    let g = grid(&[
        &["Compte", "Libellé", "Débit", "Crédit"],
        &["7190", "Remboursements", "10", "250"],
        &["6171", "Salaires", "40", "40"],
    ]);
    let p = prepare(&g, &config(&g, Some("UA"), Some("ADM")), &ctx(&f, "BLOCK")).unwrap();
    assert!(!p.check.blocking, "{:?}", p.check.issues);
    assert_eq!(account_total(&p, Some("6171")), -24_000);
    // A nil net (debit = credit) writes no fact.
    assert!(p.records.iter().all(|r| r.row == 2));
}

#[test]
fn a_trial_balance_needs_an_account_and_is_not_a_driver_sheet() {
    let f = fixture();
    let g = grid(&[&["Libellé", "Débit"], &["Loyers", "10"]]);
    let mut cfg = config(&g, Some("UA"), Some("ADM"));
    cfg.columns[0].field = Field::Ignore;
    assert_eq!(
        prepare(&g, &cfg, &ctx(&f, "BLOCK")).unwrap_err(),
        "import.config.noAccount"
    );
    let mut cfg = config(&g, Some("UA"), Some("ADM"));
    cfg.target = ImportTarget::Drivers;
    assert_eq!(
        prepare(&g, &cfg, &ctx(&f, "BLOCK")).unwrap_err(),
        "import.config.balanceDrivers"
    );
}

#[test]
fn cgnc_numbering_is_recognised_by_the_longest_unique_prefix() {
    use crate::project::settings::templates::{chart, ChartTemplate};
    let mut f = fixture();
    f.settings.accounts = chart(ChartTemplate::HigherEducation);
    f.settings.mapping_rules.clear();
    let g = grid(&[
        &["Compte", "Libellé", "Débit", "Crédit"],
        &["61311000", "Loyers bâtiments", "100", ""],
        &["61740000", "Charges sociales", "50", ""],
        &["61330000", "Locations mobilières", "20", ""],
        &["71241100", "Frais de scolarité", "", "900"],
        &["61710000", "Rémunérations", "70", ""],
        &["ABC", "Compte libre", "5", ""],
        &["", "RESULTAT", "", "655"],
    ]);
    let p = prepare(&g, &config(&g, Some("UA"), Some("ADM")), &ctx(&f, "TO_CLASSIFY")).unwrap();
    assert!(!p.check.blocking, "{:?}", p.check.issues);
    let account_of = |code: &str| {
        p.records
            .iter()
            .find(|r| r.source_code == code)
            .and_then(|r| r.account.clone())
    };
    // The longest posting group code, numbered like the CGNC, that starts
    // the source code. 61311 « Honoraires vacataires » (reference 6136) is
    // not a CGNC number: the rents 61311… go to 6131 by its reference.
    assert_eq!(account_of("61311000").as_deref(), Some("6131"));
    assert_eq!(account_of("61740000").as_deref(), Some("6174"));
    assert_eq!(account_of("71241100").as_deref(), Some("712411"));
    // Then the CGNC reference of a single posting account (6133 → 61312).
    assert_eq!(account_of("61330000").as_deref(), Some("61312"));
    // 6171 is the reference of two group accounts: left to classify.
    assert_eq!(account_of("61710000"), None);
    assert_eq!(account_of("ABC"), None);
    let unmapped: Vec<_> = p.check.unmapped.iter().map(|u| u.code.as_str()).collect();
    assert_eq!(unmapped, ["61710000", "ABC"]);
    // The result row has no account number: left aside, with a warning.
    assert_eq!(p.check.rows_read, 6);
    assert_eq!(p.check.rows_ignored, 1);
    assert!(keys(&p).contains(&"import.issues.balanceNoCode"));
    assert_eq!(account_total(&p, Some("712411")), 90_000);
}

/// A mixed group that ticked the sector templates and the full CGNC: the
/// entity's ten-digit CGNC accounts are recognised by their number, never
/// by a sector account numbered freely; without the full CGNC, the
/// suggestions keep to the class of the line and put its CGNC heading first.
#[test]
fn ten_digit_cgnc_accounts_find_their_four_digit_group_account() {
    use crate::project::settings::templates::{chart, ChartTemplate};
    let merged = |templates: &[ChartTemplate]| {
        let mut accounts: Vec<Account> = Vec::new();
        for t in templates {
            for a in chart(*t) {
                if !accounts.iter().any(|b| b.code == a.code) {
                    accounts.push(a);
                }
            }
        }
        accounts
    };
    let g = grid(&[
        &["Compte", "Libellé", "Débit", "Crédit"],
        &["6126300000", "Achats de prestations de services e", "1200077", ""],
        &["6126303000", "Prestations -Professeurs associés", "2827608", ""],
        &["6137010000", "Redevances pour brevets et marques", "2425300", ""],
        &["6131200000", "Loyers", "1000", ""],
        &["7124110000", "Frais de scolarité", "", "9000"],
    ]);
    let sectors = [
        ChartTemplate::CgncSimplified,
        ChartTemplate::Clinic,
        ChartTemplate::HigherEducation,
    ];
    let mut f = fixture();
    f.settings.mapping_rules.clear();
    f.settings.accounts = merged(&[sectors.as_slice(), &[ChartTemplate::CgncComplete]].concat());
    let p = prepare(&g, &config(&g, Some("UA"), Some("ADM")), &ctx(&f, "TO_CLASSIFY")).unwrap();
    let account_of = |code: &str| {
        p.records
            .iter()
            .find(|r| r.source_code == code)
            .and_then(|r| r.account.clone())
    };
    assert_eq!(account_of("6126300000").as_deref(), Some("6126"));
    assert_eq!(account_of("6126303000").as_deref(), Some("6126"));
    assert_eq!(account_of("6137010000").as_deref(), Some("6137"));
    assert_eq!(account_of("6131200000").as_deref(), Some("6131"));
    assert_eq!(account_of("7124110000").as_deref(), Some("712411"));
    assert!(p.check.unmapped.is_empty(), "{:?}", p.check.unmapped);

    f.settings.accounts = merged(&sectors);
    let p = prepare(&g, &config(&g, Some("UA"), Some("ADM")), &ctx(&f, "TO_CLASSIFY")).unwrap();
    let line = p.check.unmapped.iter().find(|u| u.code == "6126300000").unwrap();
    assert!(!line.suggestions.is_empty());
    for s in &line.suggestions {
        assert!(s.account.starts_with('6'), "{} offered for a charge", s.account);
    }
    // 612 « Achats consommés » is a heading: its leaves sharing the 612
    // number come first.
    let first = f
        .settings
        .accounts
        .iter()
        .find(|a| a.code == line.suggestions[0].account)
        .unwrap();
    assert!(
        first.cgnc_ref.as_deref().unwrap_or("").starts_with("612"),
        "{first:?}"
    );
}
