//! Syntheses of the statistical engine (`06_Synthèse`, `08_Coût_pédagogique`,
//! R-S36 to R-S38). Every figure is a sum of engine lines; ratios are
//! computed on those sums.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::stat::{BudgetSemester, StatLine, StatModel, StatRun};
use super::{per, ratio_ppm, to_cents, PedWarning, HOUR};

/// Indicators of table 1 of `06_Synthèse` for a program or the whole pole.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatIndicators {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub converted_sessions: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub programme_sessions: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub initiation_sessions: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub surveillance_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub perm_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vacations: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub internships: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub before_ras: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ras: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub other_charges: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variable_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub permanents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub full_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_per_student: i64,
    /// Vacations ÷ teaching hours (permanents included), in cents per hour.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hour_cost: i64,
    /// Ten-thousandths of an hour per student.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hours_per_student: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub internship_weight_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ras_weight_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub full_cost_per_student: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProgramSummary {
    /// `None`: the whole pole.
    pub program: Option<String>,
    pub label: String,
    pub indicators: StatIndicators,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum NatureKey {
    Cm,
    App,
    Td,
    Tp,
    Programme,
    Initiation,
    Converted,
    Surveillance,
    Ras,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum VolumeUnit {
    Hours,
    Sessions,
    None,
}

/// Table 2 of `06_Synthèse` (by nature). Volumes in ten-thousandths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NatureRow {
    pub nature: NatureKey,
    pub unit: VolumeUnit,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub volume: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub per_student: i64,
}

/// Table 3 of `06_Synthèse` (by cohort).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CohortRow {
    pub cohort: String,
    pub program: String,
    pub curriculum: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub level: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub sessions: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_s1: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_s2: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost_year: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ras: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub per_student: i64,
}

/// Table 4 of `06_Synthèse` (by curriculum).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CurriculumRow {
    pub curriculum: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub per_student: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub share_ppm: i64,
}

/// `08_Coût_pédagogique` table B (by level of study).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LevelRow {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub level: i64,
    pub curricula: Vec<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub sessions: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub before_ras: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ras: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub per_student: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub share_ppm: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatReport {
    pub scenario: String,
    /// One summary per program, then the whole pole.
    pub programs: Vec<ProgramSummary>,
    pub natures: Vec<NatureRow>,
    pub cohorts: Vec<CohortRow>,
    pub curricula: Vec<CurriculumRow>,
    pub levels: Vec<LevelRow>,
    pub warnings: Vec<PedWarning>,
}

fn sessions(l: &StatLine) -> i64 {
    l.programme_sessions + l.initiation_sessions + l.converted_sessions
}

/// Indicators of a set of lines (R-S36, R-S37).
pub fn indicators<'a>(lines: impl Iterator<Item = &'a StatLine> + Clone) -> StatIndicators {
    let sum = |f: fn(&StatLine) -> i64| lines.clone().map(f).sum::<i64>();
    let mut i = StatIndicators {
        headcount: lines
            .clone()
            .filter(|l| l.semester == BudgetSemester::S1)
            .map(|l| l.headcount)
            .sum(),
        teaching_hours: sum(|l| l.teaching_hours),
        converted_sessions: sum(|l| l.converted_sessions),
        programme_sessions: sum(|l| l.programme_sessions),
        initiation_sessions: sum(|l| l.initiation_sessions),
        surveillance_hours: sum(|l| l.surveillance_hours),
        vac_hours: sum(|l| l.vac_hours),
        perm_hours: sum(|l| l.perm_hours),
        vacations: sum(|l| l.vacations),
        internships: sum(|l| l.internships),
        before_ras: sum(|l| l.before_ras),
        ras: sum(|l| l.ras),
        other_charges: sum(|l| l.other_charges),
        variable_cost: sum(|l| l.variable_cost),
        permanents: sum(|l| l.permanents),
        full_cost: sum(|l| l.full_cost),
        ..StatIndicators::default()
    };
    i.cost_per_student = per(i.variable_cost, i.headcount, 0, 0);
    i.full_cost_per_student = per(i.full_cost, i.headcount, 0, 0);
    i.hours_per_student = per(i.teaching_hours, i.headcount, 0, 0);
    i.hour_cost = if i.teaching_hours == 0 {
        0
    } else {
        to_cents(Decimal::new(i.vacations, 2) * Decimal::from(HOUR) / Decimal::from(i.teaching_hours))
    };
    i.vac_share_ppm = ratio_ppm(i.vac_hours, i.teaching_hours);
    i.internship_weight_ppm = ratio_ppm(i.internships, i.before_ras);
    i.ras_weight_ppm = ratio_ppm(i.ras, i.variable_cost);
    i
}

/// Builds every synthesis of a run.
pub fn report(model: &StatModel, run: &StatRun) -> StatReport {
    let lines = &run.lines;
    let mut programs: Vec<ProgramSummary> = model
        .programs
        .iter()
        .map(|p| ProgramSummary {
            program: Some(p.code.clone()),
            label: p.label.clone(),
            indicators: indicators(lines.iter().filter(|l| l.program == p.code)),
        })
        .collect();
    let total = indicators(lines.iter());
    programs.push(ProgramSummary {
        program: None,
        label: String::new(),
        indicators: total.clone(),
    });

    let sum = |f: fn(&StatLine) -> i64| lines.iter().map(f).sum::<i64>();
    let nat = |nature, unit, volume, cost| NatureRow {
        nature,
        unit,
        volume,
        cost,
        share_ppm: ratio_ppm(cost, total.variable_cost),
        per_student: per(cost, total.headcount, 0, 0),
    };
    let natures = vec![
        nat(
            NatureKey::Cm,
            VolumeUnit::Hours,
            sum(|l| l.cm_hours),
            sum(|l| l.vac_cm),
        ),
        nat(
            NatureKey::App,
            VolumeUnit::Hours,
            sum(|l| l.app_hours),
            sum(|l| l.vac_app),
        ),
        nat(
            NatureKey::Td,
            VolumeUnit::Hours,
            sum(|l| l.td_hours),
            sum(|l| l.vac_td),
        ),
        nat(
            NatureKey::Tp,
            VolumeUnit::Hours,
            sum(|l| l.tp_hours),
            sum(|l| l.vac_tp),
        ),
        nat(
            NatureKey::Programme,
            VolumeUnit::Sessions,
            sum(|l| l.programme_sessions),
            sum(|l| l.programme_cost),
        ),
        nat(
            NatureKey::Initiation,
            VolumeUnit::Sessions,
            sum(|l| l.initiation_sessions),
            sum(|l| l.initiation_cost),
        ),
        nat(
            NatureKey::Converted,
            VolumeUnit::Sessions,
            sum(|l| l.converted_sessions),
            sum(|l| l.converted_cost),
        ),
        nat(
            NatureKey::Surveillance,
            VolumeUnit::Hours,
            sum(|l| l.surveillance_hours),
            sum(|l| l.surveillance),
        ),
        nat(NatureKey::Ras, VolumeUnit::None, 0, total.ras),
        nat(NatureKey::Other, VolumeUnit::None, 0, total.other_charges),
    ];

    let cohorts = model
        .cohorts
        .iter()
        .filter_map(|c| {
            let of: Vec<&StatLine> = lines.iter().filter(|l| l.cohort == c.label).collect();
            let first = of.first()?;
            let cost = |s: BudgetSemester| {
                of.iter()
                    .filter(|l| l.semester == s)
                    .map(|l| l.variable_cost)
                    .sum::<i64>()
            };
            let year = of.iter().map(|l| l.variable_cost).sum::<i64>();
            Some(CohortRow {
                cohort: c.label.clone(),
                program: c.program.clone(),
                curriculum: c.curriculum.clone(),
                level: c.level,
                headcount: first.headcount,
                teaching_hours: of.iter().map(|l| l.teaching_hours).sum(),
                sessions: of.iter().map(|l| sessions(l)).sum(),
                cost_s1: cost(BudgetSemester::S1),
                cost_s2: cost(BudgetSemester::S2),
                cost_year: year,
                ras: of.iter().map(|l| l.ras).sum(),
                per_student: per(year, first.headcount, 0, 0),
            })
        })
        .collect();

    let mut by_curr: BTreeMap<String, Vec<&StatLine>> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for l in lines {
        if !order.contains(&l.curriculum) {
            order.push(l.curriculum.clone());
        }
        by_curr.entry(l.curriculum.clone()).or_default().push(l);
    }
    let curricula = order
        .iter()
        .map(|c| {
            let ind = indicators(by_curr.get(c).map(Vec::as_slice).unwrap_or(&[]).iter().copied());
            CurriculumRow {
                curriculum: c.clone(),
                headcount: ind.headcount,
                teaching_hours: ind.teaching_hours,
                cost: ind.variable_cost,
                per_student: ind.cost_per_student,
                share_ppm: ratio_ppm(ind.variable_cost, total.variable_cost),
            }
        })
        .collect();

    let mut levels_seen: Vec<i64> = lines.iter().map(|l| l.level).collect();
    levels_seen.sort_unstable();
    levels_seen.dedup();
    let levels = levels_seen
        .into_iter()
        .map(|lv| {
            let of = lines.iter().filter(move |l| l.level == lv);
            let ind = indicators(of.clone());
            let mut curricula: Vec<String> = of.clone().map(|l| l.curriculum.clone()).collect();
            curricula.dedup();
            curricula.sort();
            curricula.dedup();
            LevelRow {
                level: lv,
                curricula,
                headcount: ind.headcount,
                teaching_hours: ind.teaching_hours,
                sessions: of.clone().map(sessions).sum(),
                before_ras: ind.before_ras,
                ras: ind.ras,
                total: ind.variable_cost,
                per_student: ind.cost_per_student,
                share_ppm: ratio_ppm(ind.variable_cost, total.variable_cost),
            }
        })
        .collect();

    StatReport {
        scenario: model.scenario.code.clone(),
        programs,
        natures,
        cohorts,
        curricula,
        levels,
        warnings: run.warnings.clone(),
    }
}
