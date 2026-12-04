//! Concordance check of an import (PRD EX-PE70): the engines recompute the
//! workbook from its input sheets, then every total that Excel computed and
//! cached in the restitution sheets (`06_Synthèse` for the statistical
//! method, `DASHBOARD` for the nominative one) is compared with the engine,
//! within the tolerances of `expected_results.json` (1 MAD, 0.1 h, 1e-4).
//!
//! The cells are located by their labels (column B or I) and their headers,
//! not by fixed addresses, so that a moved row is still found.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::nominal::{NomModel, NomRun};
use super::nominal_report::{cohort_costs, dashboard, CostColumnKind, DashColumn, NomFilter};
use super::stat_report::{StatIndicators, StatReport};
use super::workbook::{parse_number, Grid, Sheets};
use super::{hours_dec, money_dec, to_cents, HOUR, PPM};

/// Sheets read by the check (cached values only, never their formulas).
pub const CHECK_SHEETS: [&str; 2] = ["06_Synthèse", "DASHBOARD"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum CheckUnit {
    /// Values in cents.
    Money,
    /// Values in ten-thousandths of an hour (or of a count).
    Hours,
    /// Values in millionths.
    Ratio,
}

impl CheckUnit {
    fn tolerance(self) -> Decimal {
        match self {
            Self::Money => Decimal::ONE,
            Self::Hours => Decimal::new(1, 1),
            Self::Ratio => Decimal::new(1, 4),
        }
    }

    fn scale(self, x: Decimal) -> i64 {
        let factor = match self {
            Self::Money => 100,
            Self::Hours => HOUR,
            Self::Ratio => PPM,
        };
        to_cents(x * Decimal::from(factor) / Decimal::from(100))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ConcordanceLine {
    pub sheet: String,
    /// Address of the Excel cell (`G19`).
    pub cell: String,
    /// Label of the row, as written in the workbook.
    pub label: String,
    /// Header of the column (program, « Décaissé »…).
    pub column: String,
    pub unit: CheckUnit,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub excel: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub engine: i64,
    /// Excel − engine, in the same unit.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub diff: i64,
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Concordance {
    pub checked: usize,
    pub gaps: usize,
    pub lines: Vec<ConcordanceLine>,
    /// Why nothing could be compared (i18n key under
    /// `pedagogy.concordance`), e.g. the restitution sheet is missing.
    pub skipped: Option<String>,
}

impl Concordance {
    fn skipped(code: &str) -> Self {
        Self {
            skipped: Some(code.to_owned()),
            ..Self::default()
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn compare(
        &mut self,
        sheet: &str,
        row: usize,
        col: usize,
        label: &str,
        column: &str,
        engine: Decimal,
        unit: CheckUnit,
        grid: &Grid,
    ) {
        let Some(excel) = cell(grid, row, col).and_then(parse_number) else {
            return;
        };
        let ok = (excel - engine).abs() <= unit.tolerance();
        self.checked += 1;
        if !ok {
            self.gaps += 1;
        }
        self.lines.push(ConcordanceLine {
            sheet: sheet.to_owned(),
            cell: address(row, col),
            label: label.to_owned(),
            column: column.to_owned(),
            unit,
            excel: unit.scale(excel),
            engine: unit.scale(engine),
            diff: unit.scale(excel - engine),
            ok,
        });
    }
}

fn cell(grid: &Grid, row: usize, col: usize) -> Option<&str> {
    grid.get(row).and_then(|r| r.get(col)).map(|s| s.trim())
}

/// `(0, 1)` → `B1`.
fn address(row: usize, col: usize) -> String {
    let mut letters = String::new();
    let mut n = col + 1;
    while n > 0 {
        let rem = (n - 1) % 26;
        letters.insert(0, char::from(b'A' + u8::try_from(rem).unwrap_or(0)));
        n = (n - 1) / 26;
    }
    format!("{letters}{}", row + 1)
}

fn find_row(grid: &Grid, col: usize, label: &str, from: usize) -> Option<usize> {
    (from..grid.len()).find(|r| cell(grid, *r, col) == Some(label))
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

pub type StatGetter = fn(&StatIndicators) -> (Decimal, CheckUnit);

/// Rows of the table « 1. Indicateurs clés par filière » of `06_Synthèse`.
pub fn stat_getters() -> Vec<(&'static str, StatGetter)> {
    use CheckUnit::{Hours, Money, Ratio};
    vec![
        ("Effectif", |i| (Decimal::from(i.headcount), Hours)),
        ("Heures d'enseignement (CM, APP, TD, TP)", |i| {
            (h(i.teaching_hours), Hours)
        }),
        ("Séances des stages exprimés en heures (÷ 20 h × 5)", |i| {
            (h(i.converted_sessions), Hours)
        }),
        ("Séances de stage du programme", |i| {
            (h(i.programme_sessions), Hours)
        }),
        ("Séances de stage d'initiation", |i| {
            (h(i.initiation_sessions), Hours)
        }),
        ("Heures de surveillance", |i| (h(i.surveillance_hours), Hours)),
        ("Heures vacataires", |i| (h(i.vac_hours), Hours)),
        ("Heures permanents (valorisées à 0)", |i| {
            (h(i.perm_hours), Hours)
        }),
        ("Coût des vacations", |i| (m(i.vacations), Money)),
        ("Coût de l'encadrement des stages", |i| (m(i.internships), Money)),
        ("Coût variable hors retenue", |i| (m(i.before_ras), Money)),
        ("Retenue à la source", |i| (m(i.ras), Money)),
        ("Autres charges", |i| (m(i.other_charges), Money)),
        ("Coût variable total", |i| (m(i.variable_cost), Money)),
        ("Coût des enseignants permanents (salaires)", |i| {
            (m(i.permanents), Money)
        }),
        ("Coût complet (variable + permanents)", |i| {
            (m(i.full_cost), Money)
        }),
        ("Coût variable par étudiant", |i| (m(i.cost_per_student), Money)),
        (
            "Coût moyen de l'heure d'enseignement (vacations ÷ heures)",
            |i| (m(i.hour_cost), Money),
        ),
        ("Heures d'enseignement par étudiant", |i| {
            (h(i.hours_per_student), Hours)
        }),
        ("Part vacataires (heures d'enseignement)", |i| {
            (r(i.vac_share_ppm), Ratio)
        }),
        ("Poids des stages (hors retenue)", |i| {
            (r(i.internship_weight_ppm), Ratio)
        }),
        ("Poids de la retenue dans le coût total", |i| {
            (r(i.ras_weight_ppm), Ratio)
        }),
        ("Coût complet par étudiant", |i| {
            (m(i.full_cost_per_student), Money)
        }),
    ]
}

pub type DashGetter = fn(&DashColumn) -> (Decimal, CheckUnit);

/// Rows of the tables 1 (décaissé, `valued = false`) and 2 (valorisé) of
/// `DASHBOARD`.
pub fn dash_getters(valued: bool) -> Vec<(&'static str, DashGetter)> {
    use CheckUnit::{Hours, Money, Ratio};
    let mut v: Vec<(&'static str, DashGetter)> = vec![
        ("Heures à dispenser (h)", |d| (h(d.hours), Hours)),
        ("Heures permanents, y c. directrice pédagogique (h)", |d| {
            (h(d.perm_hours), Hours)
        }),
        ("Heures vacataires (h)", |d| (h(d.vac_hours), Hours)),
        ("dont directrice pédagogique (h)", |d| {
            (h(d.director_hours), Hours)
        }),
        ("Coût vacataires (MAD)", |d| (m(d.vac_cost), Money)),
        ("Étudiants concernés", |d| (Decimal::from(d.students), Hours)),
        ("Heures par étudiant (h)", |d| (h(d.hours_per_student), Hours)),
        ("Part des permanents : heures", |d| {
            (r(d.perm_hours_share_ppm), Ratio)
        }),
        ("Part des permanents : valeur", |d| {
            (r(d.perm_value_share_ppm), Ratio)
        }),
        ("Cible de part des permanents (heures)", |d| {
            (r(d.target_ppm), Ratio)
        }),
        ("Écart à la cible (points)", |d| (r(d.gap_ppm), Ratio)),
        ("Chiffre d'affaires (MAD)", |d| (m(d.revenue), Money)),
    ];
    if valued {
        v.extend::<[(&'static str, DashGetter); 6]>([
            ("Coût horaire moyen des permanents (MAD/h)", |d| {
                (m(d.perm_hourly), Money)
            }),
            ("Coût permanents valorisé (MAD)", |d| (m(d.permanents), Money)),
            ("Coût pédagogique valorisé (MAD)", |d| (m(d.cost), Money)),
            ("Coût pédagogique par étudiant (MAD)", |d| {
                (m(d.cost_per_student), Money)
            }),
            ("Coût pédagogique par heure dispensée (MAD/h)", |d| {
                (m(d.cost_per_hour), Money)
            }),
            ("Marge sur coût pédagogique (MAD)", |d| (m(d.margin), Money)),
        ]);
    } else {
        v.extend::<[(&'static str, DashGetter); 6]>([
            (
                "Quote-part des salaires (50 % par semestre, parts égales)",
                |d| (r(d.salary_share_ppm), Ratio),
            ),
            ("Salaires des permanents, quote-part (MAD)", |d| {
                (m(d.permanents), Money)
            }),
            ("Coût complet décaissé (MAD)", |d| (m(d.cost), Money)),
            ("Coût complet par étudiant (MAD)", |d| {
                (m(d.cost_per_student), Money)
            }),
            ("Coût complet par heure dispensée (MAD/h)", |d| {
                (m(d.cost_per_hour), Money)
            }),
            ("Marge sur coût complet (MAD)", |d| (m(d.margin), Money)),
        ]);
    }
    v
}

const COL_B: usize = 1;

/// `06_Synthèse`, table 1: every indicator × every program and the pole.
pub fn check_statistical(sheets: &Sheets, rep: &StatReport) -> Concordance {
    let sheet = CHECK_SHEETS[0];
    let Some(grid) = sheets.get(sheet) else {
        return Concordance::skipped("noSheet");
    };
    let Some(head) = find_row(grid, COL_B, "Indicateur", 0) else {
        return Concordance::skipped("noTable");
    };
    let headers: Vec<(usize, &str)> = grid[head]
        .iter()
        .enumerate()
        .skip(COL_B + 1)
        .map(|(c, s)| (c, s.trim()))
        .filter(|(_, s)| !s.is_empty() && *s != "Unité")
        .collect();
    let mut out = Concordance::default();
    for (label, get) in stat_getters() {
        let Some(row) = find_row(grid, COL_B, label, head + 1) else {
            continue;
        };
        for p in &rep.programs {
            let col = match &p.program {
                Some(name) => headers.iter().find(|(_, s)| s == name),
                // The pole is the last column of the table.
                None => headers.last(),
            };
            let Some((col, header)) = col else {
                continue;
            };
            let (engine, unit) = get(&p.indicators);
            out.compare(sheet, row, *col, label, header, engine, unit, grid);
        }
    }
    if out.checked == 0 {
        out.skipped = Some("noTable".to_owned());
    }
    out
}

/// `DASHBOARD` without filter: tables 1 and 2, then the scenarios.
pub fn check_nominative(sheets: &Sheets, model: &NomModel, run: &NomRun) -> Concordance {
    let sheet = CHECK_SHEETS[1];
    let Some(grid) = sheets.get(sheet) else {
        return Concordance::skipped("noSheet");
    };
    // The cached values follow the filters of the sheet (C4, F4).
    let unfiltered = |label: &str, col: usize| {
        find_row(grid, COL_B, label, 0)
            .and_then(|r| grid.get(r).and_then(|row| row.get(col + 1)))
            .is_none_or(|v| v.trim() == "Tous")
    };
    if !unfiltered("Promotion", COL_B)
        || !(0..grid.len()).all(|r| cell(grid, r, 4) != Some("Semestre") || cell(grid, r, 5) == Some("Tous"))
    {
        return Concordance::skipped("filtered");
    }
    let d = dashboard(
        model,
        run,
        NomFilter {
            year: None,
            semester: None,
        },
    );
    let mut out = Concordance::default();
    for (valued, label_col, value_col, column) in [(false, COL_B, 6, "Décaissé"), (true, 8, 13, "Valorisé")]
    {
        let data = if valued { &d.valued } else { &d.cash };
        for (label, get) in dash_getters(valued) {
            let Some(row) = find_row(grid, label_col, label, 0) else {
                continue;
            };
            let (engine, unit) = get(data);
            out.compare(sheet, row, value_col, label, column, engine, unit, grid);
        }
    }
    // Table 4: « Situation actuelle », then one row per scenario (column K).
    let costs = cohort_costs(model, run);
    let current = costs.columns.iter().find(|c| c.kind == CostColumnKind::Prorata);
    let scenarios = costs
        .columns
        .iter()
        .filter(|c| c.kind == CostColumnKind::Scenario);
    if let Some(start) = find_row(grid, 8, "Situation actuelle", 0) {
        for (i, col) in current.into_iter().chain(scenarios).enumerate() {
            let row = start + i;
            let label = cell(grid, row, 8).unwrap_or_default().to_owned();
            out.compare(
                sheet,
                row,
                10,
                &label,
                "Coût complet décaissé",
                m(col.full_cost),
                CheckUnit::Money,
                grid,
            );
        }
    }
    if out.checked == 0 {
        out.skipped = Some("noTable".to_owned());
    }
    out
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn addresses_follow_excel() {
        assert_eq!(address(0, 0), "A1");
        assert_eq!(address(18, 6), "G19");
        assert_eq!(address(1, 26), "AA2");
    }

    #[test]
    fn tolerances_are_inclusive() {
        let grid: Grid = vec![vec![String::new(), "x".into(), "100.009".into()]];
        let mut c = Concordance::default();
        c.compare(
            "S",
            0,
            2,
            "x",
            "c",
            Decimal::new(10_000, 2),
            CheckUnit::Hours,
            &grid,
        );
        c.compare(
            "S",
            0,
            2,
            "x",
            "c",
            Decimal::new(9_000, 2),
            CheckUnit::Money,
            &grid,
        );
        assert_eq!((c.checked, c.gaps), (2, 1));
        assert_eq!(c.lines[0].excel, 1_000_090);
        assert_eq!(c.lines[1].engine, 9_000);
    }

    #[test]
    fn a_missing_sheet_is_reported() {
        let model = crate::demo::pedagogy_models::nominative();
        let run = super::super::nominal::run(&model);
        let c = check_nominative(&Sheets::new(), &model, &run);
        assert_eq!(c.skipped.as_deref(), Some("noSheet"));
        let model = crate::demo::pedagogy_models::statistical();
        let rep = super::super::stat_report::report(&model, &super::super::stat::run(&model));
        assert_eq!(
            check_statistical(&Sheets::new(), &rep).skipped.as_deref(),
            Some("noSheet")
        );
    }
}
