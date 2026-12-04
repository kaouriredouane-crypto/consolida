//! Comparisons of the statistical budget (EX-PE12, EX-D08):
//! - two curricula of a program, level by level, at identical headcounts;
//! - the active scenario and its variants, side by side.
//!
//! Both rerun the engine on a copy of the model: every figure comes from
//! the same rules as the reports.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::stat::{self, StatLine, StatModel, StatScenario};
use super::stat_report::{indicators, ProgramSummary, StatIndicators};

/// Figures of one level under one curriculum.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LevelFigures {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variable_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_per_student: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LevelComparison {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub level: i64,
    /// Headcount of the cohorts of the level, kept identical for both.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount: i64,
    /// `None` when the curriculum does not describe the level.
    pub a: Option<LevelFigures>,
    pub b: Option<LevelFigures>,
    /// Variable cost of B minus A, when both describe the level.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub cost_gap: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CurriculumComparison {
    pub program: String,
    pub a: String,
    pub b: String,
    pub levels: Vec<LevelComparison>,
    /// Totals on the levels both curricula describe.
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub common_levels: Vec<i64>,
    pub common_a: StatIndicators,
    pub common_b: StatIndicators,
    /// B minus A on the common levels.
    pub gap: Gap,
}

/// Differences between two sets of indicators (second minus first).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Gap {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vacations: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub internships: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ras: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variable_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_per_student: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_share_ppm: i64,
}

impl Gap {
    pub fn between(a: &StatIndicators, b: &StatIndicators) -> Self {
        Gap {
            headcount: b.headcount - a.headcount,
            teaching_hours: b.teaching_hours - a.teaching_hours,
            vacations: b.vacations - a.vacations,
            internships: b.internships - a.internships,
            ras: b.ras - a.ras,
            variable_cost: b.variable_cost - a.variable_cost,
            cost_per_student: b.cost_per_student - a.cost_per_student,
            vac_share_ppm: b.vac_share_ppm - a.vac_share_ppm,
        }
    }
}

/// Curricula of each program (in the order of their first line).
pub fn curricula(model: &StatModel) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for l in &model.lines {
        let list = out.entry(l.program.clone()).or_default();
        if !list.contains(&l.curriculum) {
            list.push(l.curriculum.clone());
        }
    }
    out
}

fn levels_of(model: &StatModel, program: &str, curriculum: &str) -> BTreeSet<i64> {
    model
        .lines
        .iter()
        .filter(|l| l.program == program && l.curriculum == curriculum)
        .map(|l| l.year)
        .collect()
}

/// Engine lines of `program` when every cohort of it follows `curriculum`.
fn lines_with(model: &StatModel, program: &str, curriculum: &str) -> Vec<StatLine> {
    let mut m = model.clone();
    for c in m.cohorts.iter_mut().filter(|c| c.program == program) {
        c.curriculum = curriculum.to_owned();
    }
    stat::run(&m)
        .lines
        .into_iter()
        .filter(|l| l.program == program)
        .collect()
}

/// Compares two curricula of a program at identical headcounts (EX-PE12).
pub fn compare_curricula(model: &StatModel, program: &str, a: &str, b: &str) -> CurriculumComparison {
    let mut headcounts: BTreeMap<i64, i64> = BTreeMap::new();
    for c in model.cohorts.iter().filter(|c| c.program == program) {
        *headcounts.entry(c.level).or_default() += c.headcount;
    }
    let (levels_a, levels_b) = (levels_of(model, program, a), levels_of(model, program, b));
    let (lines_a, lines_b) = (lines_with(model, program, a), lines_with(model, program, b));
    let figures = |lines: &[StatLine], described: &BTreeSet<i64>, level: i64| {
        described.contains(&level).then(|| {
            let i = indicators(lines.iter().filter(|l| l.level == level));
            LevelFigures {
                teaching_hours: i.teaching_hours,
                variable_cost: i.variable_cost,
                cost_per_student: i.cost_per_student,
            }
        })
    };
    let levels = headcounts
        .iter()
        .map(|(level, headcount)| {
            let a = figures(&lines_a, &levels_a, *level);
            let b = figures(&lines_b, &levels_b, *level);
            let cost_gap = a
                .as_ref()
                .zip(b.as_ref())
                .map(|(a, b)| b.variable_cost - a.variable_cost);
            LevelComparison {
                level: *level,
                headcount: *headcount,
                a,
                b,
                cost_gap,
            }
        })
        .collect();
    let common: Vec<i64> = headcounts
        .keys()
        .copied()
        .filter(|l| levels_a.contains(l) && levels_b.contains(l))
        .collect();
    let on_common = |lines: &[StatLine]| indicators(lines.iter().filter(|l| common.contains(&l.level)));
    let (common_a, common_b) = (on_common(&lines_a), on_common(&lines_b));
    CurriculumComparison {
        program: program.to_owned(),
        a: a.to_owned(),
        b: b.to_owned(),
        levels,
        gap: Gap::between(&common_a, &common_b),
        common_a,
        common_b,
        common_levels: common,
    }
}

/// Results of one scenario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ScenarioResult {
    pub code: String,
    pub active: bool,
    pub pole: StatIndicators,
    pub programs: Vec<ProgramSummary>,
    /// Pole of this scenario minus pole of the active one.
    pub gap: Gap,
}

fn run_scenario(model: &StatModel, scenario: &StatScenario, active: bool) -> ScenarioResult {
    let mut m = model.clone();
    m.scenario = scenario.clone();
    let lines = stat::run(&m).lines;
    ScenarioResult {
        code: scenario.code.clone(),
        active,
        pole: indicators(lines.iter()),
        gap: Gap::default(),
        programs: model
            .programs
            .iter()
            .map(|p| ProgramSummary {
                program: Some(p.code.clone()),
                label: p.label.clone(),
                indicators: indicators(lines.iter().filter(|l| l.program == p.code)),
            })
            .collect(),
    }
}

/// The active scenario, then each variant (empty without variant).
pub fn compare_scenarios(model: &StatModel) -> Vec<ScenarioResult> {
    if model.variants.is_empty() {
        return Vec::new();
    }
    let active = run_scenario(model, &model.scenario, true);
    let variants: Vec<ScenarioResult> = model
        .variants
        .iter()
        .map(|v| {
            let mut r = run_scenario(model, v, false);
            r.gap = Gap::between(&active.pole, &r.pole);
            r
        })
        .collect();
    std::iter::once(active).chain(variants).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::pedagogy_models::statistical;

    #[test]
    fn a_curriculum_compared_with_itself_shows_no_gap() {
        let m = statistical();
        let program = m.programs[0].code.clone();
        let c = compare_curricula(&m, &program, "Nouveau", "Nouveau");
        assert_eq!(c.common_a, c.common_b);
        assert!(!c.common_levels.is_empty());
    }

    #[test]
    fn the_comparison_keeps_the_headcounts_and_marks_undescribed_levels() {
        let m = statistical();
        let program = m.programs[0].code.clone();
        let c = compare_curricula(&m, &program, "Nouveau", "Ancien");
        let total: i64 = m
            .cohorts
            .iter()
            .filter(|x| x.program == program)
            .map(|x| x.headcount)
            .sum();
        assert_eq!(c.levels.iter().map(|l| l.headcount).sum::<i64>(), total);
        for l in &c.levels {
            assert_eq!(
                l.a.is_some(),
                levels_of(&m, &program, "Nouveau").contains(&l.level)
            );
            assert_eq!(
                l.b.is_some(),
                levels_of(&m, &program, "Ancien").contains(&l.level)
            );
        }
        // The level figures add up to the totals on the common levels.
        let sum: i64 = c
            .levels
            .iter()
            .filter(|l| c.common_levels.contains(&l.level))
            .filter_map(|l| l.a.as_ref())
            .map(|f| f.variable_cost)
            .sum();
        assert_eq!(sum, c.common_a.variable_cost);
    }

    #[test]
    fn a_heavier_curriculum_costs_more() {
        let mut m = statistical();
        let program = m.programs[0].code.clone();
        let extra: Vec<_> = m
            .lines
            .iter()
            .filter(|l| l.program == program && l.curriculum == "Nouveau")
            .map(|l| {
                let mut x = l.clone();
                x.curriculum = "Nouveau bis".into();
                x.cm += 10 * super::super::HOUR;
                x
            })
            .collect();
        m.lines.extend(extra);
        let c = compare_curricula(&m, &program, "Nouveau", "Nouveau bis");
        assert!(c.common_b.teaching_hours > c.common_a.teaching_hours);
        assert!(c.common_b.variable_cost > c.common_a.variable_cost);
        assert_eq!(
            c.gap.variable_cost,
            c.common_b.variable_cost - c.common_a.variable_cost
        );
        let level_gaps: i64 = c.levels.iter().filter_map(|l| l.cost_gap).sum();
        assert_eq!(level_gaps, c.gap.variable_cost);
        assert!(curricula(&m)[&program].contains(&"Nouveau bis".to_owned()));
    }

    #[test]
    fn scenarios_side_by_side_start_with_the_active_one() {
        let mut m = statistical();
        m.variants.clear();
        assert!(compare_scenarios(&m).is_empty());
        let mut high = m.scenario.clone();
        high.code = "Haut".into();
        high.headcount_var_ppm = 100_000;
        m.variants.push(high);
        let r = compare_scenarios(&m);
        assert_eq!(r.len(), 2);
        assert!(r[0].active && !r[1].active);
        assert_eq!(r[0].pole, indicators(stat::run(&m).lines.iter()));
        assert!(r[1].pole.headcount > r[0].pole.headcount);
        assert_eq!(r[0].gap, Gap::default());
        assert_eq!(
            r[1].gap.variable_cost,
            r[1].pole.variable_cost - r[0].pole.variable_cost
        );
        let by_program: i64 = r[1].programs.iter().map(|p| p.indicators.variable_cost).sum();
        assert_eq!(by_program, r[1].pole.variable_cost);
    }
}
