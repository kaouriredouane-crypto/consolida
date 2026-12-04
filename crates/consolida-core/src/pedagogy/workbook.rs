//! Reading of the reference workbooks (`fixtures/pedagogique/*.xlsx`). The
//! interface reads the file (SheetJS) and sends, for each input sheet, a grid
//! of cell texts; numbers are sent at full precision and parsed here as
//! decimals. Only the input sheets are read: every computed sheet is
//! recomputed by the engines.

use std::collections::BTreeMap;
use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::AppError;

use super::nominal::{
    Assignment, CalendarMonth, GroupMode, Nature, NomCohort, NomModel, NomParams, Parity, Teacher,
    TeacherStatus,
};
use super::stat::{
    BudgetSemester, Cohort, CurriculumLine, InitiationMode, InternshipNature, PermanentMethod,
    ProgramPermanents, RateMode, RateRow, StatModel, StatParams, StatProgram, StatScenario, MAX_VARIANTS,
};
use super::{to_cents, to_hours, to_ppm, RasMethod};

/// Cell texts of one sheet, row by row (row 1 first).
pub type Grid = Vec<Vec<String>>;
/// Input sheets by name.
pub type Sheets = BTreeMap<String, Grid>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum WorkbookKind {
    /// Statistical method (Santé layout).
    Statistical,
    /// Nominative method (Architecture layout).
    Nominative,
}

pub const STAT_SHEETS: [&str; 4] = ["01_Paramètres", "02_Hypothèses", "03_Maquettes", "04_Effectifs"];
pub const NOM_SHEETS: [&str; 2] = ["PARAMETRES", "MAQUETTE"];

/// Recognises the layout of a workbook from its sheet names.
pub fn detect<S: AsRef<str>>(names: &[S]) -> Option<WorkbookKind> {
    let has = |n: &str| names.iter().any(|s| s.as_ref() == n);
    if STAT_SHEETS.iter().all(|n| has(n)) {
        Some(WorkbookKind::Statistical)
    } else if NOM_SHEETS.iter().all(|n| has(n)) {
        Some(WorkbookKind::Nominative)
    } else {
        None
    }
}

struct Sheet<'a> {
    name: &'a str,
    grid: &'a Grid,
}

fn col_index(letters: &str) -> usize {
    letters.bytes().fold(0, |acc, b| {
        acc * 26 + usize::from(b.to_ascii_uppercase() - b'A' + 1)
    }) - 1
}

impl<'a> Sheet<'a> {
    fn get(sheets: &'a Sheets, name: &'a str) -> Result<Self, AppError> {
        sheets.get(name).map(|grid| Sheet { name, grid }).ok_or_else(|| {
            AppError::new(
                "PEDAGOGY_SHEET_MISSING",
                "pedagogy.errors.sheetMissing",
                Some(name.to_owned()),
            )
        })
    }

    /// Text of a cell, by column letters and 1-based row.
    fn at(&self, col: &str, row: usize) -> &'a str {
        self.grid
            .get(row.wrapping_sub(1))
            .and_then(|r| r.get(col_index(col)))
            .map_or("", |s| s.trim())
    }

    fn err(&self, col: &str, row: usize, what: &str) -> AppError {
        AppError::new(
            "PEDAGOGY_CELL_INVALID",
            "pedagogy.errors.cellInvalid",
            Some(format!(
                "{}!{col}{row}: {what} « {} »",
                self.name,
                self.at(col, row)
            )),
        )
    }

    fn dec(&self, col: &str, row: usize) -> Result<Decimal, AppError> {
        parse_number(self.at(col, row)).ok_or_else(|| self.err(col, row, "nombre attendu"))
    }

    /// Number, empty = 0.
    fn dec0(&self, col: &str, row: usize) -> Result<Decimal, AppError> {
        if self.at(col, row).is_empty() {
            Ok(Decimal::ZERO)
        } else {
            self.dec(col, row)
        }
    }

    fn int(&self, col: &str, row: usize) -> Result<i64, AppError> {
        let d = self.dec(col, row)?;
        if d.fract().is_zero() {
            Ok(super::int_of(d))
        } else {
            Err(self.err(col, row, "entier attendu"))
        }
    }

    fn cents(&self, col: &str, row: usize) -> Result<i64, AppError> {
        Ok(to_cents(self.dec0(col, row)?))
    }

    fn hours(&self, col: &str, row: usize) -> Result<i64, AppError> {
        Ok(to_hours(self.dec0(col, row)?))
    }

    fn ppm(&self, col: &str, row: usize) -> Result<i64, AppError> {
        Ok(to_ppm(self.dec0(col, row)?))
    }

    fn yes(&self, col: &str, row: usize) -> bool {
        self.at(col, row).eq_ignore_ascii_case("oui")
    }

    fn rows(&self) -> usize {
        self.grid.len()
    }
}

/// Parses a number sent by the interface: plain or scientific notation,
/// with a dot or a comma as decimal separator.
pub fn parse_number(s: &str) -> Option<Decimal> {
    let t = s.trim().replace(['\u{a0}', ' '], "").replace(',', ".");
    if t.is_empty() {
        return None;
    }
    Decimal::from_str(&t)
        .ok()
        .or_else(|| Decimal::from_scientific(&t.to_ascii_lowercase()).ok())
}

// ---------------------------------------------------------------- statistical

/// Values of the named cells of `02_Hypothèses` (name in C, value in D).
fn named<'a>(h: &Sheet<'a>) -> BTreeMap<&'a str, usize> {
    (1..=h.rows())
        .filter(|r| !h.at("C", *r).is_empty())
        .map(|r| (h.at("C", r), r))
        .collect()
}

/// Reads a statistical workbook (Santé layout).
pub fn read_statistical(sheets: &Sheets) -> Result<StatModel, AppError> {
    let p = Sheet::get(sheets, "01_Paramètres")?;
    let h = Sheet::get(sheets, "02_Hypothèses")?;
    let m = Sheet::get(sheets, "03_Maquettes")?;
    let e = Sheet::get(sheets, "04_Effectifs")?;
    let names = named(&h);
    let row = |n: &str| {
        names.get(n).copied().ok_or_else(|| {
            AppError::new(
                "PEDAGOGY_CELL_INVALID",
                "pedagogy.errors.nameMissing",
                Some(n.to_owned()),
            )
        })
    };
    let num = |n: &str| -> Result<Decimal, AppError> { h.dec0("D", row(n)?) };
    let int = |n: &str| -> Result<i64, AppError> { h.int("D", row(n)?) };
    let ppm = |n: &str| -> Result<i64, AppError> { h.ppm("D", row(n)?) };
    let text = |n: &str| -> Result<&str, AppError> { Ok(h.at("D", row(n)?)) };

    // Rate grid: header row holds « Poids <filière> » columns.
    let header = (1..=h.rows())
        .find(|r| h.at("B", *r) == "Grade" && h.at("D", *r) == "CM")
        .ok_or_else(|| h.err("B", 36, "en-tête de la grille des taux introuvable"))?;
    let weight_cols: Vec<(String, String)> = ["G", "H", "I", "J", "K", "L"]
        .iter()
        .filter_map(|c| {
            h.at(c, header)
                .strip_prefix("Poids ")
                .map(|p| ((*c).to_owned(), p.trim().to_owned()))
        })
        .collect();
    let mut programs = Vec::new();
    for (_, code) in &weight_cols {
        let teachers_row = (1..=h.rows())
            .find(|r| h.at("C", *r).starts_with("eAPP") && h.at("B", *r).ends_with(code.as_str()))
            .ok_or_else(|| h.err("C", 8, &format!("enseignants APP de {code} introuvables")))?;
        programs.push(StatProgram {
            code: code.clone(),
            label: code.clone(),
            app_teachers: h.int("D", teachers_row)?,
        });
    }
    let mut rates = Vec::new();
    let mut r = header + 1;
    while !h.at("B", r).is_empty() {
        let rate = |c: &str| -> Result<Option<i64>, AppError> {
            if parse_number(h.at(c, r)).is_none() {
                Ok(None)
            } else {
                h.cents(c, r).map(Some)
            }
        };
        let mut weights = BTreeMap::new();
        for (c, code) in &weight_cols {
            weights.insert(code.clone(), h.ppm(c, r)?);
        }
        rates.push(RateRow {
            grade: h.at("B", r).to_owned(),
            attachment: h.at("C", r).to_owned(),
            cm: rate("D")?,
            td: rate("E")?,
            tp: rate("F")?,
            weights,
        });
        r += 1;
    }

    // Active scenario (01_Paramètres!C6) in the scenario table.
    let scen_name = p.at("C", 6);
    let scen_header = (1..=h.rows())
        .find(|r| h.at("B", *r) == "Cas" && h.at("D", *r).starts_with("Var."))
        .ok_or_else(|| h.err("B", 65, "table des scénarios introuvable"))?;
    let read_scenario = |s: usize| -> Result<StatScenario, AppError> {
        let mut cursors_ppm = BTreeMap::new();
        for c in ["E", "F", "G"] {
            if let Some(code) = h.at(c, scen_header).strip_prefix("Curseur ") {
                cursors_ppm.insert(code.trim().to_owned(), h.ppm(c, s)?);
            }
        }
        Ok(StatScenario {
            code: h.at("B", s).to_owned(),
            headcount_var_ppm: h.ppm("D", s)?,
            cursors_ppm,
            vac_share_ppm: h.ppm("H", s)?,
            rate_var_ppm: h.ppm("I", s)?,
            rate_mode: if h.at("J", s).eq_ignore_ascii_case("maximum") {
                RateMode::Maximum
            } else {
                RateMode::Average
            },
            internship_var_ppm: h.ppm("K", s)?,
            size_var_ppm: h.ppm("L", s)?,
            ras_rate_ppm: h.ppm("M", s)?,
        })
    };
    // Every row of the table: the active one, then the others as variants
    // to compare side by side.
    let scen_rows: Vec<usize> = (scen_header + 1..=h.rows())
        .take_while(|r| !h.at("B", *r).is_empty())
        .take(MAX_VARIANTS + 1)
        .collect();
    let s = scen_rows
        .iter()
        .copied()
        .find(|r| h.at("B", *r) == scen_name)
        .ok_or_else(|| p.err("C", 6, "scénario introuvable dans 02_Hypothèses"))?;
    let scenario = read_scenario(s)?;
    let mut variants = Vec::new();
    for r in scen_rows.into_iter().filter(|r| *r != s) {
        variants.push(read_scenario(r)?);
    }

    let mut permanents = Vec::new();
    for r in 25..=p.rows() {
        let program = p.at("B", r);
        if program.is_empty() || !programs.iter().any(|x| x.code == program) {
            continue;
        }
        permanents.push(ProgramPermanents {
            program: program.to_owned(),
            payroll_cents: p.cents("C", r)?,
            share_ppm: p.ppm("D", r)?,
            hourly_cents: p.cents("E", r)?,
        });
    }
    let params = StatParams {
        td_size: int("tTD")?,
        tp_size: int("tTP")?,
        app_size: int("tAPP")?,
        internship_size: int("tSTG")?,
        students_per_supervisor: int("tSV")?,
        amphi_capacity: int("pAmphi")?,
        opening_threshold: int("pSeuil")?,
        vac_share_max_ppm: ppm("pVacMax")?,
        session_rate_cents: to_cents(num("pTauxSeance")?),
        sessions_per_week: int("pJours")?,
        hours_per_week: to_hours(num("HSem")?),
        s1_key_ppm: ppm("pCleS1")?,
        surveillance_rate_cents: to_cents(num("pTauxSurv")?),
        ras_method: if text("pRASMeth")?.eq_ignore_ascii_case("brut") {
            RasMethod::Brut
        } else {
            RasMethod::Majoration
        },
        ras_on_internships: text("pRASStage")?.eq_ignore_ascii_case("oui"),
        other_charges_ppm: ppm("pCharges")?,
        initiation_mode: if p.at("C", 7).eq_ignore_ascii_case("heures") {
            InitiationMode::Hours
        } else {
            InitiationMode::Sessions
        },
        permanents_included: p.yes("C", 20),
        permanent_method: if p.at("C", 21).to_lowercase().starts_with("masse") {
            PermanentMethod::Payroll
        } else {
            PermanentMethod::HourlyCost
        },
        permanents,
    };

    let mut lines = Vec::new();
    for r in 6..=m.rows() {
        if m.at("B", r).is_empty() || m.at("D", r).is_empty() {
            continue;
        }
        let semester = match m.at("F", r) {
            "S1" => BudgetSemester::S1,
            "S2" => BudgetSemester::S2,
            "S1+S2" => BudgetSemester::Both,
            _ => return Err(m.err("F", r, "S1, S2 ou S1+S2 attendu")),
        };
        let nature = match m.at("R", r) {
            "" => InternshipNature::None,
            "Programme" => InternshipNature::Programme,
            "Initiation" => InternshipNature::Initiation,
            "Heures" => InternshipNature::Hours,
            _ => return Err(m.err("R", r, "nature de stage inconnue")),
        };
        lines.push(CurriculumLine {
            program: m.at("B", r).to_owned(),
            curriculum: m.at("C", r).to_owned(),
            year: m.int("D", r)?,
            semester_cursus: m.at("E", r).to_owned(),
            semester,
            code: m.at("G", r).to_owned(),
            label: m.at("H", r).to_owned(),
            internship: m.yes("I", r),
            cm: m.hours("J", r)?,
            app: m.hours("K", r)?,
            td: m.hours("L", r)?,
            tp: m.hours("M", r)?,
            stage: m.hours("N", r)?,
            eval: m.hours("O", r)?,
            weeks: m.hours("Q", r)?,
            nature,
            source_row: u32::try_from(r).unwrap_or(u32::MAX),
        });
    }
    let mut cohorts = Vec::new();
    for r in 6..=e.rows() {
        // Skip blank rows and the « Total » row (no level).
        if e.at("B", r).is_empty() || e.at("D", r).is_empty() {
            continue;
        }
        cohorts.push(Cohort {
            label: e.at("B", r).to_owned(),
            program: e.at("C", r).to_owned(),
            level: e.int("D", r)?,
            curriculum: e.at("E", r).to_owned(),
            headcount: e.int("F", r)?,
        });
    }
    Ok(StatModel {
        programs,
        params,
        rates,
        lines,
        cohorts,
        scenario,
        variants,
    })
}

// ---------------------------------------------------------------- nominative

fn status(s: &str) -> Option<TeacherStatus> {
    match s {
        "Permanent" => Some(TeacherStatus::Permanent),
        "Vacataire" => Some(TeacherStatus::Vacataire),
        "Non imputé" => Some(TeacherStatus::NonImpute),
        _ => None,
    }
}

const MONTH_COLS: [&str; 12] = ["C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N"];

/// A date cell: `AAAA-MM-JJ…` text or an Excel serial number.
fn date_text(s: &str) -> Option<String> {
    if s.len() >= 10 && s.as_bytes().get(4) == Some(&b'-') {
        return s.get(..10).map(str::to_owned);
    }
    let serial = super::int_of(parse_number(s)?);
    // Excel serial 25569 = 1970-01-01.
    let z = serial - 25_569 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

/// Reads a nominative workbook (Architecture layout).
pub fn read_nominative(sheets: &Sheets) -> Result<NomModel, AppError> {
    let p = Sheet::get(sheets, "PARAMETRES")?;
    let m = Sheet::get(sheets, "MAQUETTE")?;
    let start_year: i64 = p
        .at("C", 6)
        .get(..4)
        .and_then(|y| y.parse().ok())
        .ok_or_else(|| p.err("C", 6, "année universitaire AAAA-AAAA attendue"))?;
    let params = NomParams {
        months_paid: p.int("C", 7)?,
        charges_ppm: p.ppm("C", 8)?,
        hours_per_day: p.hours("C", 9)?,
        weeks_per_month: p.int("C", 10)?,
        full_time_days: p.int("C", 11)?,
        service_months: p.int("C", 12)?,
        default_rate_cents: p.cents("C", 13)?,
        overtime_rate_cents: p.cents("C", 14)?,
        under_service_ppm: p.ppm("C", 15)?,
        overtime_threshold_ppm: p.ppm("C", 16)?,
        target_perm_ppm: p.ppm("C", 17)?,
        semesters_per_year: p.int("C", 18)?,
        director_as_permanent: p.yes("C", 19),
        odd_salary_share_ppm: p.ppm("C", 36)?,
        ras_rate_ppm: p.ppm("C", 101)?,
        tuition_cents: p.cents("C", 102)?,
        scenario_rates_cents: [103, 104]
            .iter()
            .filter(|r| !p.at("C", **r).is_empty())
            .map(|r| p.cents("C", *r))
            .collect::<Result<_, _>>()?,
    };
    let mut cohorts = Vec::new();
    for r in 22..=26 {
        if p.at("B", r).is_empty() {
            continue;
        }
        cohorts.push(NomCohort {
            year: p.int("B", r)?,
            label: p.at("C", r).to_owned(),
            active: p.yes("D", r),
            headcount: p.int("E", r)?,
        });
    }
    let mut natures = Vec::new();
    for r in 31..=34 {
        if p.at("B", r).is_empty() {
            continue;
        }
        natures.push(Nature {
            code: p.at("B", r).to_owned(),
            mode: if p.at("C", r) == "Promotion entière" {
                GroupMode::Whole
            } else {
                GroupMode::BySize
            },
            size: p.int("D", r)?,
        });
    }
    let calendar = MONTH_COLS
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let idx = i64::try_from(i).unwrap_or(0);
            let (y, mo) = if idx < 3 {
                (start_year, 10 + idx)
            } else {
                (start_year + 1, idx - 2)
            };
            Ok(CalendarMonth {
                month: format!("{y:04}-{mo:02}"),
                weeks: p.hours(c, 41)?,
                parity: match p.at(c, 42) {
                    "Impair" => Parity::Odd,
                    "Pair" => Parity::Even,
                    _ => Parity::None,
                },
                internship_weight_ppm: p.ppm(c, 45)?,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    let mut teachers = Vec::new();
    for r in 51..=80 {
        let code = p.at("B", r);
        if code.is_empty() {
            continue;
        }
        let Some(st) = status(p.at("C", r)) else {
            return Err(p.err("C", r, "statut Permanent, Vacataire ou Non imputé attendu"));
        };
        let rate = p.cents("F", r)?;
        teachers.push(Teacher {
            code: code.to_owned(),
            status: st,
            monthly_cents: p.cents("E", r)?,
            hourly_cents: (rate > 0).then_some(rate),
            days_per_week: p.hours("G", r)?,
            grade: p.at("H", r).to_owned(),
            start: date_text(p.at("M", r)),
            contract: p.at("L", r).to_owned(),
        });
    }
    let mut assignments = Vec::new();
    for r in 7..=m.rows() {
        if m.at("A", r).is_empty() || m.at("B", r).is_empty() {
            continue;
        }
        let Some(st) = status(m.at("I", r)) else {
            return Err(m.err("I", r, "statut Permanent, Vacataire ou Non imputé attendu"));
        };
        let semester = m
            .at("C", r)
            .trim_start_matches(['S', 's'])
            .parse()
            .map_err(|_| m.err("C", r, "semestre S1…S10 attendu"))?;
        assignments.push(Assignment {
            id: m.at("A", r).to_owned(),
            year: m.int("B", r)?,
            semester,
            module_code: m.at("D", r).to_owned(),
            module_label: m.at("E", r).to_owned(),
            element: m.at("F", r).to_owned(),
            nature: m.at("G", r).to_owned(),
            hours: m.hours("H", r)?,
            status: st,
            teacher: m.at("J", r).to_owned(),
            group_from: m.int("K", r)?,
            group_to: m.int("L", r)?,
            source_row: u32::try_from(r).unwrap_or(u32::MAX),
        });
    }
    Ok(NomModel {
        params,
        cohorts,
        natures,
        calendar,
        teachers,
        assignments,
    })
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn numbers_and_dates_are_parsed_like_excel() {
        assert_eq!(
            parse_number("53.7082066869301"),
            Some(Decimal::new(537_082_066_869_301, 13))
        );
        assert_eq!(parse_number("1e-3"), Some(Decimal::new(1, 3)));
        assert_eq!(parse_number("1 250,5"), Some(Decimal::new(12_505, 1)));
        assert_eq!(parse_number("Non autorisé"), None);
        assert_eq!(date_text("46296").as_deref(), Some("2026-10-01"));
        assert_eq!(date_text("2026-11-15T00:00:00").as_deref(), Some("2026-11-15"));
        assert_eq!(col_index("A"), 0);
        assert_eq!(col_index("AA"), 26);
    }

    #[test]
    fn layouts_are_recognised_by_sheet_names() {
        assert_eq!(detect(&STAT_SHEETS), Some(WorkbookKind::Statistical));
        assert_eq!(
            detect(&["PARAMETRES", "MAQUETTE", "DASHBOARD"]),
            Some(WorkbookKind::Nominative)
        );
        assert_eq!(detect(&["Feuil1"]), None);
    }
}
