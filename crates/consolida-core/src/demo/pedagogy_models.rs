//! Generated pedagogical workbooks of the demo project (no real data): a
//! statistical model laid out like the Santé reference workbook and a
//! nominative one laid out like the Architecture workbook, both small and
//! deterministic. Teacher codes are fictitious (`ENS-1xx`).

use std::collections::BTreeMap;

use crate::pedagogy::nominal::{
    Assignment, CalendarMonth, GroupMode, Nature, NomCohort, NomModel, NomParams, Parity, Teacher,
    TeacherStatus,
};
use crate::pedagogy::stat::{
    BudgetSemester, Cohort, CurriculumLine, InitiationMode, InternshipNature, PermanentMethod, RateMode,
    RateRow, StatModel, StatParams, StatProgram, StatScenario,
};
use crate::pedagogy::{RasMethod, HOUR};

const PROGRAMS: [&str; 2] = ["Médecine", "Pharmacie"];

fn rate(grade: &str, attachment: &str, cm: i64, td: i64, tp: i64, w: [i64; 2]) -> RateRow {
    RateRow {
        grade: grade.to_owned(),
        attachment: attachment.to_owned(),
        cm: Some(cm * 100),
        td: Some(td * 100),
        tp: Some(tp * 100),
        weights: PROGRAMS.iter().map(|p| (*p).to_owned()).zip(w).collect(),
    }
}

#[allow(clippy::too_many_arguments)]
fn module(
    program: &str,
    year: i64,
    semester: BudgetSemester,
    code: String,
    label: &str,
    hours: [i64; 4],
    eval: i64,
    row: u32,
) -> CurriculumLine {
    CurriculumLine {
        program: program.to_owned(),
        curriculum: curriculum(year).to_owned(),
        year,
        semester_cursus: String::new(),
        semester,
        code,
        label: label.to_owned(),
        internship: false,
        cm: hours[0] * HOUR,
        app: hours[1] * HOUR,
        td: hours[2] * HOUR,
        tp: hours[3] * HOUR,
        stage: 0,
        eval: eval * HOUR,
        weeks: 0,
        nature: InternshipNature::None,
        source_row: row,
    }
}

/// Level 3 still follows the former curriculum (as in the reference workbook).
fn curriculum(year: i64) -> &'static str {
    if year >= 3 {
        "Ancien"
    } else {
        "Nouveau"
    }
}

fn prefix(program: &str) -> String {
    program.chars().take(3).collect::<String>().to_uppercase()
}

const LABELS: [&str; 4] = [
    "Sciences fondamentales",
    "Méthodologie",
    "Pratique clinique",
    "Santé publique",
];

/// Statistical model of the demo (two programs, three levels).
pub fn statistical() -> StatModel {
    let mut lines = Vec::new();
    let mut row = 6_u32;
    for (pi, program) in PROGRAMS.iter().enumerate() {
        let p = i64::try_from(pi).unwrap_or(0);
        for year in 1..=3_i64 {
            for (si, semester) in [BudgetSemester::S1, BudgetSemester::S2].into_iter().enumerate() {
                let s = i64::try_from(si).unwrap_or(0);
                for (k, label) in LABELS.iter().enumerate() {
                    let k = i64::try_from(k).unwrap_or(0);
                    let cm = 24 + 6 * k + 4 * year - 3 * p;
                    let app = if pi == 0 && k == 2 { 12 + 2 * year } else { 0 };
                    let td = 6 + 2 * ((k + s) % 3);
                    let tp = if k == 0 || k == 2 { 8 + 2 * p } else { 0 };
                    let code = format!("{}{year}{}{k}", prefix(program), s + 1);
                    lines.push(module(
                        program,
                        year,
                        semester,
                        code,
                        label,
                        [cm, app, td, tp],
                        2,
                        row,
                    ));
                    row += 1;
                }
            }
            // One internship module per year, valued in sessions.
            let mut stage = module(
                program,
                year,
                BudgetSemester::Both,
                format!("{}{year}ST", prefix(program)),
                "Stage",
                [0, 0, 0, 0],
                0,
                row,
            );
            row += 1;
            stage.internship = true;
            if pi == 1 && year == 2 {
                stage.nature = InternshipNature::Hours;
                stage.stage = 60 * HOUR;
            } else {
                stage.nature = if year == 1 {
                    InternshipNature::Initiation
                } else {
                    InternshipNature::Programme
                };
                stage.weeks = (1 + year) * HOUR;
            }
            lines.push(stage);
        }
    }
    // Draft of the next curriculum of the first program (no cohort follows
    // it yet): compared with the current one in the curriculum comparator.
    let draft: Vec<CurriculumLine> = lines
        .iter()
        .filter(|l| l.program == PROGRAMS[0] && l.curriculum == "Nouveau")
        .map(|l| {
            let mut x = l.clone();
            x.curriculum = "Nouveau 2027".to_owned();
            x.td = x.td * 3 / 2;
            x.cm -= x.cm / 5;
            x.source_row = row;
            row += 1;
            x
        })
        .collect();
    lines.extend(draft);
    let cohorts = PROGRAMS
        .iter()
        .enumerate()
        .flat_map(|(pi, program)| {
            (1..=3_i64).map(move |year| Cohort {
                label: format!("{program} N{year}"),
                program: (*program).to_owned(),
                level: year,
                curriculum: curriculum(year).to_owned(),
                headcount: if pi == 0 { 190 - 15 * year } else { 125 - 10 * year },
            })
        })
        .collect();
    StatModel {
        programs: PROGRAMS
            .iter()
            .map(|p| StatProgram {
                code: (*p).to_owned(),
                label: (*p).to_owned(),
                app_teachers: 1,
            })
            .collect(),
        params: StatParams {
            td_size: 60,
            tp_size: 40,
            app_size: 40,
            internship_size: 10,
            students_per_supervisor: 20,
            amphi_capacity: 0,
            opening_threshold: 1,
            vac_share_max_ppm: 400_000,
            session_rate_cents: 100_000,
            sessions_per_week: 5,
            hours_per_week: 20 * HOUR,
            s1_key_ppm: 500_000,
            surveillance_rate_cents: 0,
            ras_method: RasMethod::Majoration,
            ras_on_internships: true,
            other_charges_ppm: 0,
            initiation_mode: InitiationMode::Sessions,
            permanents_included: false,
            permanent_method: PermanentMethod::HourlyCost,
            permanents: Vec::new(),
        },
        rates: vec![
            rate("Professeur", "Faculté", 900, 900, 900, [300_000, 200_000]),
            rate(
                "Professeur assistant",
                "Faculté",
                600,
                500,
                500,
                [500_000, 500_000],
            ),
            rate(
                "Intervenant externe",
                "Hors faculté",
                400,
                300,
                300,
                [200_000, 300_000],
            ),
        ],
        lines,
        cohorts,
        scenario: StatScenario {
            code: "Central".to_owned(),
            headcount_var_ppm: 0,
            cursors_ppm: PROGRAMS
                .iter()
                .map(|p| ((*p).to_owned(), 0))
                .collect::<BTreeMap<_, _>>(),
            vac_share_ppm: 400_000,
            rate_var_ppm: 0,
            rate_mode: RateMode::Average,
            internship_var_ppm: 0,
            size_var_ppm: 0,
            ras_rate_ppm: 300_000,
        },
        variants: vec![StatScenario {
            code: "Haut".to_owned(),
            headcount_var_ppm: 100_000,
            cursors_ppm: PROGRAMS
                .iter()
                .map(|p| ((*p).to_owned(), 0))
                .collect::<BTreeMap<_, _>>(),
            vac_share_ppm: 500_000,
            rate_var_ppm: 50_000,
            rate_mode: RateMode::Average,
            internship_var_ppm: 0,
            size_var_ppm: 0,
            ras_rate_ppm: 300_000,
        }],
    }
}

fn teacher(code: &str, status: TeacherStatus, monthly: i64, hourly: Option<i64>, days: i64) -> Teacher {
    Teacher {
        code: code.to_owned(),
        status,
        monthly_cents: monthly * 100,
        hourly_cents: hourly.map(|h| h * 100),
        days_per_week: days,
        grade: String::new(),
        start: None,
        contract: match status {
            TeacherStatus::Permanent => "Semi-permanent".to_owned(),
            TeacherStatus::Vacataire => "Vacataire".to_owned(),
            TeacherStatus::NonImpute => "Direction pédagogique".to_owned(),
        },
    }
}

/// (year, semester, module, element, nature, hours, status, teacher, from, to)
type Line = (
    i64,
    i64,
    &'static str,
    &'static str,
    &'static str,
    i64,
    TeacherStatus,
    &'static str,
    i64,
    i64,
);

const P: TeacherStatus = TeacherStatus::Permanent;
const V: TeacherStatus = TeacherStatus::Vacataire;
const N: TeacherStatus = TeacherStatus::NonImpute;

const LINES: [Line; 18] = [
    (
        1,
        1,
        "M1",
        "Atelier de projet 1",
        "Atelier",
        96,
        P,
        "ENS-101",
        1,
        1,
    ),
    (
        1,
        1,
        "M1",
        "Atelier de projet 1",
        "Atelier",
        96,
        V,
        "ENS-111",
        2,
        99,
    ),
    (
        1,
        1,
        "M2",
        "Histoire de l'architecture",
        "CM",
        32,
        V,
        "ENS-112",
        1,
        99,
    ),
    (
        1,
        1,
        "M3",
        "Dessin et représentation",
        "TD",
        48,
        P,
        "ENS-102",
        1,
        99,
    ),
    (
        1,
        2,
        "M4",
        "Atelier de projet 2",
        "Atelier",
        96,
        P,
        "ENS-103",
        1,
        1,
    ),
    (
        1,
        2,
        "M4",
        "Atelier de projet 2",
        "Atelier",
        96,
        V,
        "ENS-113",
        2,
        99,
    ),
    (1, 2, "M5", "Construction 1", "CM", 32, V, "ENS-114", 1, 99),
    (1, 2, "M6", "Géométrie descriptive", "TD", 32, N, "ENS-121", 1, 99),
    (1, 2, "M7", "Stage ouvrier", "Stage", 48, N, "ENS-121", 1, 99),
    (
        2,
        3,
        "M8",
        "Atelier de projet 3",
        "Atelier",
        96,
        P,
        "ENS-104",
        1,
        1,
    ),
    (
        2,
        3,
        "M8",
        "Atelier de projet 3",
        "Atelier",
        96,
        V,
        "ENS-111",
        2,
        2,
    ),
    (
        2,
        3,
        "M9",
        "Théorie de l'architecture",
        "CM",
        32,
        P,
        "ENS-101",
        1,
        99,
    ),
    (2, 3, "M10", "Structures", "TD", 48, V, "ENS-131", 1, 99),
    (
        2,
        4,
        "M11",
        "Atelier de projet 4",
        "Atelier",
        96,
        P,
        "ENS-102",
        1,
        1,
    ),
    (
        2,
        4,
        "M11",
        "Atelier de projet 4",
        "Atelier",
        96,
        V,
        "À POURVOIR",
        2,
        99,
    ),
    (2, 4, "M12", "Urbanisme", "CM", 32, P, "ENS-199", 1, 99),
    (2, 4, "M13", "Matériaux", "TD", 32, V, "ENS-112", 1, 99),
    (2, 4, "M14", "Stage de chantier", "Stage", 48, N, "ENS-121", 1, 99),
];

/// Nominative model of the demo (two active cohorts).
pub fn nominative() -> NomModel {
    let weeks = [4, 4, 4, 3, 3, 4, 4, 4, 0, 0, 0, 0];
    let calendar = weeks
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let i = i64::try_from(i).unwrap_or(0);
            let (y, m) = if i < 3 { (2026, 10 + i) } else { (2027, i - 2) };
            CalendarMonth {
                month: format!("{y:04}-{m:02}"),
                weeks: w * HOUR,
                parity: match i {
                    0..=3 => Parity::Odd,
                    4..=7 => Parity::Even,
                    _ => Parity::None,
                },
                internship_weight_ppm: if i == 7 { 1_000_000 } else { 0 },
            }
        })
        .collect();
    let assignments = LINES
        .iter()
        .enumerate()
        .map(|(i, l)| Assignment {
            id: format!("L{:03}", i + 1),
            year: l.0,
            semester: l.1,
            module_code: l.2.to_owned(),
            module_label: l.3.to_owned(),
            element: l.3.to_owned(),
            nature: l.4.to_owned(),
            hours: l.5 * HOUR,
            status: l.6,
            teacher: l.7.to_owned(),
            group_from: l.8,
            group_to: l.9,
            source_row: u32::try_from(i + 7).unwrap_or(u32::MAX),
        })
        .collect();
    NomModel {
        params: NomParams {
            months_paid: 12,
            charges_ppm: 0,
            hours_per_day: 8 * HOUR,
            weeks_per_month: 4,
            full_time_days: 5,
            service_months: 11,
            default_rate_cents: 25_000,
            overtime_rate_cents: 25_000,
            under_service_ppm: 900_000,
            overtime_threshold_ppm: 1_000_000,
            target_perm_ppm: 600_000,
            semesters_per_year: 2,
            director_as_permanent: true,
            odd_salary_share_ppm: 500_000,
            ras_rate_ppm: 300_000,
            tuition_cents: 7_500_000,
            scenario_rates_cents: vec![30_000, 35_000],
        },
        cohorts: vec![
            NomCohort {
                year: 1,
                label: "1ère année".to_owned(),
                active: true,
                headcount: 48,
            },
            NomCohort {
                year: 2,
                label: "2ème année".to_owned(),
                active: true,
                headcount: 36,
            },
            NomCohort {
                year: 3,
                label: "3ème année".to_owned(),
                active: false,
                headcount: 30,
            },
        ],
        natures: vec![
            Nature {
                code: "CM".to_owned(),
                mode: GroupMode::Whole,
                size: 30,
            },
            Nature {
                code: "TD".to_owned(),
                mode: GroupMode::BySize,
                size: 30,
            },
            Nature {
                code: "Atelier".to_owned(),
                mode: GroupMode::BySize,
                size: 16,
            },
            Nature {
                code: "Stage".to_owned(),
                mode: GroupMode::Whole,
                size: 30,
            },
        ],
        calendar,
        teachers: vec![
            teacher("ENS-101", P, 15_000, None, 25_000),
            teacher("ENS-102", P, 16_000, None, 25_000),
            teacher("ENS-103", P, 14_000, None, 20_000),
            teacher("ENS-104", P, 15_000, None, 20_000),
            teacher("ENS-111", V, 0, Some(320), 0),
            teacher("ENS-112", V, 0, Some(300), 0),
            teacher("ENS-113", V, 0, Some(320), 0),
            teacher("ENS-114", V, 0, Some(280), 0),
            teacher("ENS-121", N, 0, None, 0),
            teacher("À POURVOIR", V, 0, None, 0),
        ],
        assignments,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pedagogy::nominal::run;
    use crate::pedagogy::nominal_report::{cohort_costs, dashboard, NomFilter};
    use crate::pedagogy::stat;
    use crate::pedagogy::stat_report::report;

    #[test]
    fn demo_workbooks_produce_consistent_reports() {
        let m = statistical();
        let r = report(&m, &stat::run(&m));
        let pole = &r.programs.last().unwrap().indicators;
        assert!(pole.variable_cost > 0 && pole.ras > 0 && pole.internships > 0);
        assert_eq!(
            r.cohorts.iter().map(|c| c.cost_year).sum::<i64>(),
            pole.variable_cost
        );

        let n = nominative();
        let run = run(&n);
        let d = dashboard(&n, &run, NomFilter::default());
        assert!(d.cash.cost > d.valued.cost && d.valued.permanents > 0);
        // ENS-131 and ENS-199 are not in the referential: reported, not hidden.
        assert!(run
            .warnings
            .iter()
            .any(|w| w.code == "unknownTeacher" && w.subject == "ENS-131"));
        assert!(run
            .warnings
            .iter()
            .any(|w| w.code == "inconsistentStatus" && w.subject == "ENS-199"));
        let costs = cohort_costs(&n, &run);
        assert_eq!(costs.columns.len(), 4);
        assert!(costs.columns.iter().all(|c| c.full_cost > 0));
    }
}
