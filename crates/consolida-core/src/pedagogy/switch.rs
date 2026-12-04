//! Switch of a program from the statistical to the nominative method
//! (EX-PE02): the curriculum of each cohort becomes assignment lines that
//! the user completes (teacher, groups), with no teacher yet.
//!
//! The result is a starting point, not a budget: the lines carry the hours
//! of the curriculum; the calendar, the teachers and the rates are to be
//! checked in the editors.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::nominal::{
    Assignment, CalendarMonth, GroupMode, Nature, NomCohort, NomModel, NomParams, Parity, TeacherStatus,
};
use super::stat::{BudgetSemester, StatModel};
use super::{int_of, HOUR, PPM};

/// What the generation could not carry over as such.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SwitchReport {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cohorts: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub lines: i64,
    /// Levels where several curricula coexist: only the first is used.
    pub merged_levels: Vec<i64>,
}

/// Natures of the generated model, with the group sizes of the statistical
/// parameters.
fn natures(stat: &StatModel) -> Vec<Nature> {
    let p = &stat.params;
    let by_size = |code: &str, size: i64| Nature {
        code: code.to_owned(),
        mode: if size > 0 {
            GroupMode::BySize
        } else {
            GroupMode::Whole
        },
        size,
    };
    vec![
        Nature {
            code: "CM".to_owned(),
            mode: GroupMode::Whole,
            size: 0,
        },
        by_size("APP", p.app_size),
        by_size("TD", p.td_size),
        by_size("TP", p.tp_size),
        by_size("Stage", p.internship_size),
        Nature {
            code: "Evaluation".to_owned(),
            mode: GroupMode::Whole,
            size: 0,
        },
    ]
}

/// Natures of the existing model, completed by those the lines need.
fn merged_natures(stat: &StatModel, base: Option<&NomModel>) -> Vec<Nature> {
    let Some(b) = base else {
        return natures(stat);
    };
    let mut out = b.natures.clone();
    for n in natures(stat) {
        if !out.iter().any(|x| x.code.eq_ignore_ascii_case(&n.code)) {
            out.push(n);
        }
    }
    out
}

/// Twelve months from `start` (`AAAA-MM`): 4 weeks in the first eight,
/// odd semester on the first four, even on the next four, internships on
/// the four after. To be checked in the calendar editor.
pub fn starting_calendar(start: &str) -> Vec<CalendarMonth> {
    let (y, m) = start
        .split_once('-')
        .and_then(|(y, m)| Some((y.parse::<i64>().ok()?, m.parse::<i64>().ok()?)))
        .filter(|(_, m)| (1..=12).contains(m))
        .unwrap_or((2026, 10));
    (0..12)
        .map(|i| {
            let n = (m - 1) + i;
            CalendarMonth {
                month: format!("{:04}-{:02}", y + n / 12, n % 12 + 1),
                weeks: if i < 8 { 4 * HOUR } else { 0 },
                parity: match i {
                    0..=3 => Parity::Odd,
                    4..=7 => Parity::Even,
                    _ => Parity::None,
                },
                internship_weight_ppm: if (8..12).contains(&i) { PPM / 4 } else { 0 },
            }
        })
        .collect()
}

/// Splits an annual line between the two semesters with the S1 key; the
/// two parts add up to the hours.
fn split(hours: i64, key_ppm: i64) -> (i64, i64) {
    let first = int_of(Decimal::from(hours) * Decimal::new(key_ppm, 6));
    (first, hours - first)
}

/// Nominative model of one program. `base` keeps the parameters, natures
/// and teachers of a nominative model that already exists.
pub fn nominal_from_stat(
    stat: &StatModel,
    program: &str,
    start: &str,
    base: Option<&NomModel>,
) -> (NomModel, SwitchReport) {
    let mut report = SwitchReport::default();
    // One cohort per level; the first curriculum of a level is used.
    let mut levels: BTreeMap<i64, (String, String, i64)> = BTreeMap::new();
    for c in stat.cohorts.iter().filter(|c| c.program == program) {
        match levels.get_mut(&c.level) {
            Some(entry) => {
                entry.2 += c.headcount;
                if entry.1 != c.curriculum && !report.merged_levels.contains(&c.level) {
                    report.merged_levels.push(c.level);
                }
            }
            None => {
                levels.insert(c.level, (c.label.clone(), c.curriculum.clone(), c.headcount));
            }
        }
    }
    let cohorts: Vec<NomCohort> = levels
        .iter()
        .map(|(level, (label, _, headcount))| NomCohort {
            year: *level,
            label: label.clone(),
            active: true,
            headcount: *headcount,
        })
        .collect();
    let mut assignments = Vec::new();
    for (level, (_, curriculum, _)) in &levels {
        for l in stat
            .lines
            .iter()
            .filter(|l| l.program == program && l.curriculum == *curriculum && l.year == *level)
        {
            let natures = [
                ("CM", l.cm),
                ("APP", l.app),
                ("TD", l.td),
                ("TP", l.tp),
                ("Stage", l.stage),
                ("Evaluation", l.eval),
            ];
            for (nature, hours) in natures.into_iter().filter(|(_, h)| *h > 0) {
                let odd = 2 * level - 1;
                let parts = match l.semester {
                    BudgetSemester::S1 => vec![(odd, hours)],
                    BudgetSemester::S2 => vec![(odd + 1, hours)],
                    BudgetSemester::Both => {
                        let (a, b) = split(hours, stat.params.s1_key_ppm);
                        vec![(odd, a), (odd + 1, b)]
                    }
                };
                for (semester, h) in parts.into_iter().filter(|(_, h)| *h > 0) {
                    assignments.push(Assignment {
                        id: format!("G{:04}", assignments.len() + 1),
                        year: *level,
                        semester,
                        module_code: l.code.clone(),
                        module_label: l.label.clone(),
                        element: l.label.clone(),
                        nature: nature.to_owned(),
                        hours: h,
                        status: TeacherStatus::Vacataire,
                        teacher: String::new(),
                        group_from: 1,
                        group_to: 99,
                        source_row: l.source_row,
                    });
                }
            }
        }
    }
    report.cohorts = i64::try_from(cohorts.len()).unwrap_or(i64::MAX);
    report.lines = i64::try_from(assignments.len()).unwrap_or(i64::MAX);
    let params = base.map_or_else(
        || NomParams {
            months_paid: 12,
            charges_ppm: 0,
            hours_per_day: 8 * HOUR,
            weeks_per_month: 4,
            full_time_days: 5,
            service_months: 11,
            default_rate_cents: 0,
            overtime_rate_cents: 0,
            under_service_ppm: 0,
            overtime_threshold_ppm: PPM,
            target_perm_ppm: 0,
            semesters_per_year: 2,
            director_as_permanent: false,
            odd_salary_share_ppm: PPM / 2,
            ras_rate_ppm: stat.scenario.ras_rate_ppm,
            tuition_cents: 0,
            scenario_rates_cents: Vec::new(),
        },
        |b| b.params.clone(),
    );
    let model = NomModel {
        params,
        cohorts,
        natures: merged_natures(stat, base),
        calendar: base.map_or_else(|| starting_calendar(start), |b| b.calendar.clone()),
        teachers: base.map(|b| b.teachers.clone()).unwrap_or_default(),
        assignments,
    };
    (model, report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::pedagogy_models::statistical;
    use crate::pedagogy::nominal;

    #[test]
    fn every_hour_of_the_curriculum_becomes_an_assignment() {
        let stat = statistical();
        let program = stat.programs[0].code.clone();
        let (model, report) = nominal_from_stat(&stat, &program, "2026-10", None);
        assert!(report.lines > 0 && report.cohorts > 0);
        let curricula: BTreeMap<i64, &str> = stat
            .cohorts
            .iter()
            .filter(|c| c.program == program)
            .rev()
            .map(|c| (c.level, c.curriculum.as_str()))
            .collect();
        let expected: i64 = stat
            .lines
            .iter()
            .filter(|l| l.program == program && curricula.get(&l.year) == Some(&l.curriculum.as_str()))
            .map(|l| l.cm + l.app + l.td + l.tp + l.stage + l.eval)
            .sum();
        let generated: i64 = model.assignments.iter().map(|a| a.hours).sum();
        assert_eq!(generated, expected);
        // Lines to complete: no teacher yet, flagged by the engine.
        assert!(model.assignments.iter().all(|a| a.teacher.is_empty()));
        let run = nominal::run(&model);
        assert_eq!(run.lines.len(), model.assignments.len());
    }

    #[test]
    fn an_annual_line_is_split_without_losing_an_hour() {
        assert_eq!(split(15 * HOUR, 600_000), (9 * HOUR, 6 * HOUR));
        let (a, b) = split(7, 333_333);
        assert_eq!(a + b, 7);
    }

    #[test]
    fn the_starting_calendar_spans_twelve_months() {
        let cal = starting_calendar("2026-10");
        assert_eq!(cal.len(), 12);
        assert_eq!(cal[0].month, "2026-10");
        assert_eq!(cal[11].month, "2027-09");
        let weights: i64 = cal.iter().map(|m| m.internship_weight_ppm).sum();
        assert_eq!(weights, PPM);
    }
}
