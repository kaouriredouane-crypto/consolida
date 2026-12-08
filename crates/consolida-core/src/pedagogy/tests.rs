//! `pedagogy_matches_excel_fixtures`: the engines reproduce the reference
//! workbooks of `fixtures/pedagogique` within the tolerances of
//! `expected_results.json` (1 MAD, 0.1 h, 1e-4 for ratios). The workbooks are
//! read with `calamine` (cached values of the input sheets only), like the
//! interface does with SheetJS.

use std::path::PathBuf;

use calamine::{open_workbook, Data, Reader, Xlsx};
use rust_decimal::Decimal;
use serde_json::Value;

use super::concordance::{
    check_nominative, check_statistical, dash_getters, stat_getters, CheckUnit as Kind,
};
use super::nominal::{self, TeacherStatus};
use super::nominal_report::{cohort_costs, dashboard, NomFilter};
use super::stat::{self, StatLine};
use super::stat_report::report;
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

/// EX-PE70: the check of an import finds every cached total of the
/// restitution sheets equal to the engine.
#[test]
fn import_concordance_matches_cached_excel_totals() {
    let sheets = load("Budget_Pedagogique_PoleSante_ANONYMISE.xlsx");
    let model = read_statistical(&sheets).expect("Santé model");
    let rep = report(&model, &stat::run(&model));
    let c = check_statistical(&sheets, &rep);
    let gaps: Vec<_> = c.lines.iter().filter(|l| !l.ok).collect();
    assert!(gaps.is_empty(), "Santé : {gaps:#?}");
    assert_eq!(c.checked, 23 * 4, "23 indicateurs × 3 filières et le pôle");

    let sheets = load("Budget_Pedagogique_PoleArchitecture_ANONYMISE.xlsx");
    let model = read_nominative(&sheets).expect("Architecture model");
    let run = nominal::run(&model);
    let c = check_nominative(&sheets, &model, &run);
    let gaps: Vec<_> = c.lines.iter().filter(|l| !l.ok).collect();
    assert!(gaps.is_empty(), "Architecture : {gaps:#?}");
    assert_eq!(
        c.checked,
        18 * 2 + 3,
        "tableaux 1 et 2, puis 3 lignes de scénarios"
    );

    // A changed total is reported with its cell.
    let mut sheets = sheets;
    if let Some(grid) = sheets.get_mut("DASHBOARD") {
        grid[18][6] = "1371500".to_owned();
    }
    let c = check_nominative(&sheets, &model, &run);
    assert_eq!(c.gaps, 1);
    assert!(c.lines.iter().any(|l| !l.ok && l.cell == "G19"));
}

/// Steering (v1.1) on the reference workbooks: the margin is revenue − cost,
/// the parts add up to the totals, the costs are those of the engines, and
/// the break-even headcount is the smallest one that covers the cost.
#[test]
fn steering_matches_the_engines_on_the_fixtures() {
    use super::bridge::TuitionFee;
    use super::steering::{
        nominal_alerts, nominal_profitability, stat_alerts, stat_profitability, AlertCode, ProfitCoverage,
    };

    let sheets = load("Budget_Pedagogique_PoleSante_ANONYMISE.xlsx");
    let model = read_statistical(&sheets).expect("santé");
    let run = stat::run(&model);
    let rep = report(&model, &run);
    // Without fees: no revenue, no margin, one alert per program.
    let none = stat_profitability(&model, &run, &[]);
    assert_eq!(none.total.coverage, ProfitCoverage::NoRevenue);
    assert!(none.total.margin.is_none());
    assert_eq!(none.missing_fees.len(), none.programs.len());
    let alerts = stat_alerts(&model, &run, &none);
    assert_eq!(
        alerts
            .iter()
            .filter(|a| a.code == AlertCode::MissingTuition)
            .count(),
        none.programs.len()
    );
    // With a fee for every program.
    let fees: Vec<TuitionFee> = model
        .programs
        .iter()
        .enumerate()
        .map(|(i, p)| TuitionFee {
            program: p.code.clone(),
            cents: 6_000_000 + 1_000_000 * i as i64,
        })
        .collect();
    let p = stat_profitability(&model, &run, &fees);
    let pole = rep.programs.last().expect("pole");
    assert_eq!(p.total.cost, pole.indicators.full_cost);
    assert_eq!(p.total.headcount, pole.indicators.headcount);
    assert_eq!(p.total.cost, p.programs.iter().map(|r| r.cost).sum::<i64>());
    assert_eq!(p.total.revenue, p.cohorts.iter().map(|r| r.revenue).sum::<i64>());
    for r in p.programs.iter().chain(&p.cohorts) {
        let fee = r.fee.expect("fee");
        assert_eq!(r.revenue, fee * r.headcount);
        if r.coverage == ProfitCoverage::Full {
            assert_eq!(r.margin, Some(r.revenue - r.cost));
            let b = r.break_even_fixed.expect("break-even at the current groups");
            assert!(b * fee >= r.cost && (b - 1) * fee < r.cost);
            // Groups recomputed: a scope that covers its cost today has a
            // break-even at or below its headcount, and conversely.
            match r.break_even {
                Some(be) => assert!(r.margin.is_none_or(|m| m < 0) || be <= r.headcount, "{}", r.label),
                None => assert!(r.unreachable, "{}", r.label),
            }
        }
    }
    for prog in &rep.programs[..rep.programs.len() - 1] {
        let row = p
            .programs
            .iter()
            .find(|r| r.program == prog.program)
            .expect("program");
        assert_eq!(row.cost, prog.indicators.full_cost);
    }

    let sheets = load("Budget_Pedagogique_PoleArchitecture_ANONYMISE.xlsx");
    let model = read_nominative(&sheets).expect("architecture");
    let run = nominal::run(&model);
    let p = nominal_profitability(&model, &run);
    let costs = cohort_costs(&model, &run);
    let prorata = &costs.columns[1];
    assert_eq!(p.total.cost, prorata.full_cost);
    assert_eq!(p.total.margin, Some(prorata.margin));
    for (r, c) in p.cohorts.iter().zip(&prorata.cohorts) {
        assert_eq!(
            (r.revenue, r.cost, r.margin),
            (c.revenue, c.full_cost, Some(c.margin))
        );
    }
    // Individual alerts only for the readers of the salaries.
    let detailed = nominal_alerts(&model, &run, &p, true);
    let merged = nominal_alerts(&model, &run, &p, false);
    for code in [AlertCode::UnderService, AlertCode::Overtime] {
        let n = detailed.iter().filter(|a| a.code == code).count() as i64;
        let m: Vec<_> = merged.iter().filter(|a| a.code == code).collect();
        assert_eq!(m.iter().map(|a| a.count).sum::<i64>(), n);
        assert!(m.iter().all(|a| a.subject.is_empty() && a.amount.is_none()));
    }
}
