//! `pedagogy_matches_excel_fixtures`: the engines reproduce the reference
//! workbooks of `fixtures/pedagogique` within the tolerances of
//! `expected_results.json` (1 MAD, 0.1 h, 1e-4 for ratios). The workbooks are
//! read with `calamine` (cached values of the input sheets only), like the
//! interface does with SheetJS.

use std::path::PathBuf;

use calamine::{open_workbook, Data, Reader, Xlsx};
use rust_decimal::Decimal;
use serde_json::Value;

use super::nominal::{self, TeacherStatus};
use super::nominal_report::{cohort_costs, dashboard, DashColumn, NomFilter};
use super::stat::{self, StatLine};
use super::stat_report::{report, StatIndicators};
use super::workbook::{detect, parse_number, read_nominative, read_statistical, Grid, Sheets, WorkbookKind};
use super::{hours_dec, money_dec, HOUR};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pedagogique")
}

fn cell_text(d: &Data) -> String {
    match d {
        Data::Empty | Data::Error(_) => String::new(),
        Data::String(s) | Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => f.to_string(),
        Data::Bool(b) => if *b { "Oui" } else { "Non" }.to_owned(),
        Data::DateTime(dt) => dt.as_f64().to_string(),
    }
}

fn load(file: &str) -> Sheets {
    let mut wb: Xlsx<_> = open_workbook(fixtures().join(file)).expect("workbook");
    let names = wb.sheet_names().clone();
    let mut sheets = Sheets::new();
    for name in names {
        let range = wb.worksheet_range(&name).expect("sheet");
        let (r0, c0) = range.start().unwrap_or((0, 0));
        let mut grid: Grid = vec![Vec::new(); r0 as usize];
        for row in range.rows() {
            let mut cells = vec![String::new(); c0 as usize];
            cells.extend(row.iter().map(cell_text));
            grid.push(cells);
        }
        sheets.insert(name, grid);
    }
    sheets
}

fn expected() -> Value {
    let text = std::fs::read_to_string(fixtures().join("expected_results.json")).expect("json");
    serde_json::from_str(&text).expect("valid json")
}

#[derive(Clone, Copy)]
enum Kind {
    Money,
    Hours,
    Ratio,
}

struct Checker {
    tol_money: Decimal,
    tol_hours: Decimal,
    tol_ratio: Decimal,
    failures: Vec<String>,
    checked: usize,
}

impl Checker {
    fn new(exp: &Value) -> Self {
        let t = |k: &str| parse_number(&exp["tolerances"][k].to_string()).expect("tolerance");
        Self {
            tol_money: t("MAD"),
            tol_hours: t("heures"),
            tol_ratio: t("ratios"),
            failures: Vec::new(),
            checked: 0,
        }
    }

    /// `got` is already in natural units (MAD, hours, ratio).
    fn check(&mut self, what: &str, got: Decimal, want: &Value, kind: Kind) {
        let Some(want_d) = parse_number(&want.to_string()) else {
            self.failures
                .push(format!("{what}: valeur attendue illisible {want}"));
            return;
        };
        let tol = match kind {
            Kind::Money => self.tol_money,
            Kind::Hours => self.tol_hours,
            Kind::Ratio => self.tol_ratio,
        };
        self.checked += 1;
        if (got - want_d).abs() > tol {
            self.failures
                .push(format!("{what}: obtenu {got}, attendu {want_d}"));
        }
    }

    fn finish(self, min_checked: usize) {
        assert!(
            self.failures.is_empty(),
            "{} écart(s) sur {} valeurs :\n{}",
            self.failures.len(),
            self.checked,
            self.failures.join("\n")
        );
        assert!(
            self.checked >= min_checked,
            "seulement {} valeurs comparées",
            self.checked
        );
    }
}

fn m(c: i64) -> Decimal {
    money_dec(c)
}
fn h(x: i64) -> Decimal {
    hours_dec(x)
}
fn r(x: i64) -> Decimal {
    Decimal::new(x, 6)
}

type Getter = fn(&StatIndicators) -> (Decimal, Kind);

fn stat_getters() -> Vec<(&'static str, Getter)> {
    vec![
        ("Effectif", |i| (Decimal::from(i.headcount), Kind::Hours)),
        ("Heures d'enseignement (CM, APP, TD, TP)", |i| {
            (h(i.teaching_hours), Kind::Hours)
        }),
        ("Séances des stages exprimés en heures (÷ 20 h × 5)", |i| {
            (h(i.converted_sessions), Kind::Hours)
        }),
        ("Séances de stage du programme", |i| {
            (h(i.programme_sessions), Kind::Hours)
        }),
        ("Séances de stage d'initiation", |i| {
            (h(i.initiation_sessions), Kind::Hours)
        }),
        ("Heures de surveillance", |i| {
            (h(i.surveillance_hours), Kind::Hours)
        }),
        ("Heures vacataires", |i| (h(i.vac_hours), Kind::Hours)),
        ("Heures permanents (valorisées à 0)", |i| {
            (h(i.perm_hours), Kind::Hours)
        }),
        ("Coût des vacations", |i| (m(i.vacations), Kind::Money)),
        ("Coût de l'encadrement des stages", |i| {
            (m(i.internships), Kind::Money)
        }),
        ("Coût variable hors retenue", |i| (m(i.before_ras), Kind::Money)),
        ("Retenue à la source", |i| (m(i.ras), Kind::Money)),
        ("Autres charges", |i| (m(i.other_charges), Kind::Money)),
        ("Coût variable total", |i| (m(i.variable_cost), Kind::Money)),
        ("Coût des enseignants permanents (salaires)", |i| {
            (m(i.permanents), Kind::Money)
        }),
        ("Coût complet (variable + permanents)", |i| {
            (m(i.full_cost), Kind::Money)
        }),
        ("Coût variable par étudiant", |i| {
            (m(i.cost_per_student), Kind::Money)
        }),
        (
            "Coût moyen de l'heure d'enseignement (vacations ÷ heures)",
            |i| (m(i.hour_cost), Kind::Money),
        ),
        ("Heures d'enseignement par étudiant", |i| {
            (h(i.hours_per_student), Kind::Hours)
        }),
        ("Part vacataires (heures d'enseignement)", |i| {
            (r(i.vac_share_ppm), Kind::Ratio)
        }),
        ("Poids des stages (hors retenue)", |i| {
            (r(i.internship_weight_ppm), Kind::Ratio)
        }),
        ("Poids de la retenue dans le coût total", |i| {
            (r(i.ras_weight_ppm), Kind::Ratio)
        }),
        ("Coût complet par étudiant", |i| {
            (m(i.full_cost_per_student), Kind::Money)
        }),
    ]
}

fn check_sante(c: &mut Checker, exp: &Value) {
    let sheets = load("Budget_Pedagogique_PoleSante_ANONYMISE.xlsx");
    let names: Vec<&String> = sheets.keys().collect();
    assert_eq!(detect(&names), Some(WorkbookKind::Statistical));
    let model = read_statistical(&sheets).expect("Santé model");
    let run = stat::run(&model);
    let rep = report(&model, &run);
    let e = &exp["pole_sante"];

    let getters = stat_getters();
    let labels = e["indicateurs"].as_object().expect("indicateurs");
    assert_eq!(
        labels.len(),
        getters.len(),
        "indicateurs : toutes les lignes sont couvertes"
    );
    for (label, get) in &getters {
        let row = &e["indicateurs"][*label];
        assert!(row.is_object(), "indicateur absent du JSON : {label}");
        for p in &rep.programs {
            let key = p.program.clone().unwrap_or_else(|| "Pôle Santé".to_owned());
            let (got, kind) = get(&p.indicators);
            c.check(&format!("Santé / {label} / {key}"), got, &row[&key], kind);
        }
    }

    let total = rep.programs.last().map(|p| p.indicators.clone()).expect("pole");
    let natures = &e["par_nature"];
    let nature_labels = [
        "CM",
        "Travaux pratiques en petits groupes (APP)",
        "TD",
        "TP",
        "Stages du programme (séances)",
        "Stages d'initiation (séances)",
        "Stages exprimés en heures, convertis en séances",
        "Surveillance",
        "Retenue à la source sur honoraires",
        "Autres charges",
    ];
    assert_eq!(
        natures.as_object().map(|o| o.len()),
        Some(nature_labels.len() + 1)
    );
    assert_eq!(rep.natures.len(), nature_labels.len());
    for (row, label) in rep.natures.iter().zip(nature_labels) {
        let want = &natures[label];
        assert!(want.is_object(), "nature absente du JSON : {label}");
        let vol_kind = Kind::Hours;
        if !want["volume"].is_null() {
            c.check(
                &format!("Santé / nature {label} / volume"),
                h(row.volume),
                &want["volume"],
                vol_kind,
            );
        }
        c.check(
            &format!("Santé / nature {label} / coût"),
            m(row.cost),
            &want["cout"],
            Kind::Money,
        );
        c.check(
            &format!("Santé / nature {label} / part"),
            r(row.share_ppm),
            &want["part_du_cout"],
            Kind::Ratio,
        );
    }
    let nat_total: i64 = rep.natures.iter().map(|n| n.cost).sum();
    assert_eq!(
        nat_total, total.variable_cost,
        "Σ natures = coût variable total (invariant 4)"
    );
    c.check(
        "Santé / nature Total",
        m(nat_total),
        &natures["Total"]["cout"],
        Kind::Money,
    );

    for row in &rep.cohorts {
        let want = &e["par_promotion"][&row.cohort];
        assert!(want.is_object(), "promotion absente du JSON : {}", row.cohort);
        let w = |k: &str| &want[k];
        let tag = format!("Santé / {}", row.cohort);
        c.check(
            &format!("{tag} / effectif"),
            Decimal::from(row.headcount),
            w("effectif"),
            Kind::Hours,
        );
        c.check(
            &format!("{tag} / heures"),
            h(row.teaching_hours),
            w("heures_enseignement"),
            Kind::Hours,
        );
        c.check(
            &format!("{tag} / séances"),
            h(row.sessions),
            w("seances_stage"),
            Kind::Hours,
        );
        c.check(&format!("{tag} / S1"), m(row.cost_s1), w("cout_s1"), Kind::Money);
        c.check(&format!("{tag} / S2"), m(row.cost_s2), w("cout_s2"), Kind::Money);
        c.check(
            &format!("{tag} / année"),
            m(row.cost_year),
            w("cout_annee"),
            Kind::Money,
        );
        c.check(
            &format!("{tag} / retenue"),
            m(row.ras),
            w("dont_retenue"),
            Kind::Money,
        );
        c.check(
            &format!("{tag} / par étudiant"),
            m(row.per_student),
            w("cout_par_etudiant"),
            Kind::Money,
        );
        assert_eq!(row.cost_s1 + row.cost_s2, row.cost_year, "S1 + S2 = année");
    }
    let year_total: i64 = rep.cohorts.iter().map(|x| x.cost_year).sum();
    assert_eq!(year_total, total.variable_cost, "Σ promotions = total");

    let curricula = &e["par_maquette"];
    assert_eq!(curricula.as_object().map(|o| o.len()), Some(rep.curricula.len()));
    for row in &rep.curricula {
        let label = match row.curriculum.as_str() {
            "Nouveau" => "Nouvelle maquette (N1-N3)",
            "Ancien" => "Ancienne maquette (N4 et +)",
            other => other,
        };
        let want = &curricula[label];
        assert!(want.is_object(), "maquette absente du JSON : {label}");
        let tag = format!("Santé / {label}");
        c.check(
            &format!("{tag} / effectif"),
            Decimal::from(row.headcount),
            &want["effectif"],
            Kind::Hours,
        );
        c.check(
            &format!("{tag} / heures"),
            h(row.teaching_hours),
            &want["heures_enseignement"],
            Kind::Hours,
        );
        c.check(&format!("{tag} / coût"), m(row.cost), &want["cout"], Kind::Money);
        c.check(
            &format!("{tag} / par étudiant"),
            m(row.per_student),
            &want["cout_par_etudiant"],
            Kind::Money,
        );
        c.check(
            &format!("{tag} / part"),
            r(row.share_ppm),
            &want["part_du_cout"],
            Kind::Ratio,
        );
    }

    // Each line total is the sum of its rounded components.
    for l in &run.lines {
        let parts = l.vac_cm + l.vac_app + l.vac_td + l.vac_tp;
        assert_eq!(parts, l.vacations, "vacations de {} {:?}", l.cohort, l.semester);
        assert_eq!(l.vacations + l.internships + l.surveillance, l.before_ras);
        assert_eq!(l.before_ras + l.ras + l.other_charges, l.variable_cost);
        assert_eq!(l.vac_hours + l.perm_hours, l.teaching_hours);
        let _: &StatLine = l;
    }
}

type DashGetter = fn(&DashColumn) -> (Decimal, Kind);

fn dash_getters(valued: bool) -> Vec<(&'static str, DashGetter)> {
    let mut v: Vec<(&'static str, DashGetter)> = vec![
        ("Heures à dispenser (h)", |d| (h(d.hours), Kind::Hours)),
        ("Heures permanents, y c. directrice pédagogique (h)", |d| {
            (h(d.perm_hours), Kind::Hours)
        }),
        ("Heures vacataires (h)", |d| (h(d.vac_hours), Kind::Hours)),
        ("dont directrice pédagogique (h)", |d| {
            (h(d.director_hours), Kind::Hours)
        }),
        ("Coût vacataires (MAD)", |d| (m(d.vac_cost), Kind::Money)),
        ("Étudiants concernés", |d| {
            (Decimal::from(d.students), Kind::Hours)
        }),
        ("Heures par étudiant (h)", |d| {
            (h(d.hours_per_student), Kind::Hours)
        }),
        ("Part des permanents : heures", |d| {
            (r(d.perm_hours_share_ppm), Kind::Ratio)
        }),
        ("Part des permanents : valeur", |d| {
            (r(d.perm_value_share_ppm), Kind::Ratio)
        }),
        ("Cible de part des permanents (heures)", |d| {
            (r(d.target_ppm), Kind::Ratio)
        }),
        ("Écart à la cible (points)", |d| (r(d.gap_ppm), Kind::Ratio)),
        ("Chiffre d'affaires (MAD)", |d| (m(d.revenue), Kind::Money)),
    ];
    if valued {
        v.extend::<[(&'static str, DashGetter); 6]>([
            ("Coût horaire moyen des permanents (MAD/h)", |d| {
                (m(d.perm_hourly), Kind::Money)
            }),
            ("Coût permanents valorisé (MAD)", |d| {
                (m(d.permanents), Kind::Money)
            }),
            ("Coût pédagogique valorisé (MAD)", |d| (m(d.cost), Kind::Money)),
            ("Coût pédagogique par étudiant (MAD)", |d| {
                (m(d.cost_per_student), Kind::Money)
            }),
            ("Coût pédagogique par heure dispensée (MAD/h)", |d| {
                (m(d.cost_per_hour), Kind::Money)
            }),
            ("Marge sur coût pédagogique (MAD)", |d| {
                (m(d.margin), Kind::Money)
            }),
        ]);
    } else {
        v.extend::<[(&'static str, DashGetter); 6]>([
            (
                "Quote-part des salaires (50 % par semestre, parts égales)",
                |d| (r(d.salary_share_ppm), Kind::Ratio),
            ),
            ("Salaires des permanents, quote-part (MAD)", |d| {
                (m(d.permanents), Kind::Money)
            }),
            ("Coût complet décaissé (MAD)", |d| (m(d.cost), Kind::Money)),
            ("Coût complet par étudiant (MAD)", |d| {
                (m(d.cost_per_student), Kind::Money)
            }),
            ("Coût complet par heure dispensée (MAD/h)", |d| {
                (m(d.cost_per_hour), Kind::Money)
            }),
            ("Marge sur coût complet (MAD)", |d| (m(d.margin), Kind::Money)),
        ]);
    }
    v
}

fn mad(s: &str) -> Value {
    serde_json::from_str(s).expect("number")
}

fn check_architecture(c: &mut Checker, exp: &Value) {
    let sheets = load("Budget_Pedagogique_PoleArchitecture_ANONYMISE.xlsx");
    let names: Vec<&String> = sheets.keys().collect();
    assert_eq!(detect(&names), Some(WorkbookKind::Nominative));
    let model = read_nominative(&sheets).expect("Architecture model");
    let run = nominal::run(&model);
    let dash = dashboard(&model, &run, NomFilter::default());
    let e = &exp["pole_architecture"];
    for (block, col, valued) in [
        ("cout_complet_decaisse", &dash.cash, false),
        ("cout_pedagogique_valorise", &dash.valued, true),
    ] {
        let getters = dash_getters(valued);
        assert_eq!(
            e[block].as_object().map(|o| o.len()),
            Some(getters.len()),
            "{block} couvert"
        );
        for (label, get) in getters {
            let (got, kind) = get(col);
            c.check(
                &format!("Architecture / {block} / {label}"),
                got,
                &e[block][label],
                kind,
            );
        }
    }

    // Lines: months add up to the line, and the line to its cost (invariant 4).
    for l in &run.lines {
        assert_eq!(
            l.months.iter().sum::<i64>(),
            l.hours,
            "heures mensuelles de {}",
            l.id
        );
        assert_eq!(
            l.month_costs.iter().sum::<i64>(),
            l.total,
            "coûts mensuels de {}",
            l.id
        );
    }
    // Warnings (RULES.md R-N14, R-N15): reproduced and reported, never silent.
    let count = |code: &str| run.warnings.iter().filter(|w| w.code == code).count();
    assert_eq!(count("unknownTeacher"), 55, "intervenants inconnus");
    assert_eq!(count("inconsistentStatus"), 31, "statuts incohérents");

    // Permanents (R-N20 to R-N24): 4 semi-permanents, 3 168 h, U = salaries.
    assert_eq!(run.permanents.len(), 4);
    assert_eq!(
        run.permanents.iter().map(|p| p.contract_hours).sum::<i64>(),
        3_168 * HOUR
    );
    c.check(
        "Architecture / PERMANENTS!U22",
        m(run.permanents.iter().map(|p| p.off_teaching_value).sum()),
        &mad("1097142.857142857"),
        Kind::Money,
    );
    c.check(
        "Architecture / ETP",
        h(dash.service.fte),
        &mad("1.8"),
        Kind::Hours,
    );
    assert!(model
        .teachers
        .iter()
        .any(|t| t.status == TeacherStatus::NonImpute));

    // COÛT PÉDAGOGIQUE (R-N29 to R-N31).
    let cp = cohort_costs(&model, &run);
    c.check(
        "Architecture / semi-permanents nets",
        m(cp.semi_net),
        &mad("768000"),
        Kind::Money,
    );
    let want: [(&str, [&str; 3]); 4] = [
        ("parts égales", ["1371428.57", "651428.57", "720000"]),
        ("prorata", ["1371428.57", "786107.78", "585320.79"]),
        ("scénario 300", ["560571.43", "281142.86", "279428.57"]),
        ("scénario 350", ["608285.71", "310857.14", "297428.57"]),
    ];
    assert_eq!(cp.columns.len(), want.len());
    for (col, (label, values)) in cp.columns.iter().zip(want) {
        c.check(
            &format!("Architecture / {label} / total"),
            m(col.full_cost),
            &mad(values[0]),
            Kind::Money,
        );
        for (k, v) in col.cohorts.iter().zip(&values[1..]) {
            c.check(
                &format!("Architecture / {label} / {}", k.label),
                m(k.full_cost),
                &mad(v),
                Kind::Money,
            );
        }
        assert_eq!(
            col.cohorts.iter().map(|k| k.full_cost).sum::<i64>(),
            col.full_cost
        );
    }
    c.check(
        "Architecture / écart scénario 300",
        m(cp.columns[2].gap),
        &mad("-810857.14"),
        Kind::Money,
    );

    // Filters (R-N26): one cohort → half the salaries; S1 of year 2 → none.
    let y1 = dashboard(
        &model,
        &run,
        NomFilter {
            year: Some(1),
            semester: None,
        },
    );
    assert_eq!(y1.cash.salary_share_ppm, 500_000);
    assert_eq!(y1.cash.students, 30);
    let s1_y2 = dashboard(
        &model,
        &run,
        NomFilter {
            year: Some(2),
            semester: Some(1),
        },
    );
    assert_eq!(s1_y2.cash.salary_share_ppm, 0);
    assert_eq!(s1_y2.cash.hours, 0);
    let s1 = dashboard(
        &model,
        &run,
        NomFilter {
            year: None,
            semester: Some(1),
        },
    );
    assert_eq!(s1.cash.salary_share_ppm, 250_000);
    assert_eq!(s1.cash.revenue, 30 * 8_000_000 / 2);
}

#[test]
fn pedagogy_matches_excel_fixtures() {
    let exp = expected();
    let mut c = Checker::new(&exp);
    check_sante(&mut c, &exp);
    check_architecture(&mut c, &exp);
    c.finish(300);
}
