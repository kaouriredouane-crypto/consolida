//! Checks of the hypotheses changed in the application (EX-PE71). The
//! engines never panic on odd values, but a budget with negative hours or
//! amounts, or with an unknown nature, is refused with a clear message.

use std::collections::BTreeSet;

use super::nominal::NomModel;
use super::stat::{StatModel, StatScenario, MAX_VARIANTS};
use super::PPM;

/// Upper bounds, aligned on the import limits.
pub const MAX_ITEMS: usize = 5_000;
const MAX_TEXT: usize = 200;
const MAX_CENTS: i64 = 100_000_000_000;
const MAX_RATIO: i64 = 10 * PPM;

/// i18n key under `pedagogy.edit.errors.` of the first problem found.
pub type Check = Result<(), &'static str>;

fn texts<'a>(items: impl IntoIterator<Item = &'a str>) -> Check {
    if items.into_iter().any(|t| t.chars().count() > MAX_TEXT) {
        return Err("text");
    }
    Ok(())
}

fn non_negative(values: impl IntoIterator<Item = i64>) -> Check {
    if values.into_iter().any(|v| !(0..=MAX_CENTS).contains(&v)) {
        return Err("negative");
    }
    Ok(())
}

fn ratios(values: impl IntoIterator<Item = i64>) -> Check {
    if values.into_iter().any(|v| !(-MAX_RATIO..=MAX_RATIO).contains(&v)) {
        return Err("ratio");
    }
    Ok(())
}

fn month(m: &str) -> bool {
    let b = m.as_bytes();
    b.len() == 7
        && b[4] == b'-'
        && m[..4].parse::<u16>().is_ok()
        && m[5..].parse::<u8>().is_ok_and(|n| (1..=12).contains(&n))
}

fn scenario(s: &StatScenario) -> Check {
    ratios(
        [
            s.headcount_var_ppm,
            s.vac_share_ppm,
            s.rate_var_ppm,
            s.internship_var_ppm,
            s.size_var_ppm,
            s.ras_rate_ppm,
        ]
        .into_iter()
        .chain(s.cursors_ppm.values().copied()),
    )
}

/// Names (curricula, scenarios, natures, grades): non empty and unique
/// within their list, ignoring case and outer spaces.
fn names<'a>(items: impl IntoIterator<Item = &'a str>, code: &'static str) -> Check {
    let mut seen = BTreeSet::new();
    for n in items {
        let k = n.trim().to_lowercase();
        if k.is_empty() || !seen.insert(k) {
            return Err(code);
        }
    }
    Ok(())
}

pub fn check_stat(m: &StatModel) -> Check {
    if m.lines.len() > MAX_ITEMS
        || m.cohorts.len() > MAX_ITEMS
        || m.rates.len() > MAX_ITEMS
        || m.variants.len() > MAX_VARIANTS
    {
        return Err("tooMany");
    }
    let p = &m.params;
    non_negative([
        p.td_size,
        p.tp_size,
        p.app_size,
        p.internship_size,
        p.students_per_supervisor,
        p.amphi_capacity,
        p.opening_threshold,
        p.session_rate_cents,
        p.sessions_per_week,
        p.hours_per_week,
        p.surveillance_rate_cents,
    ])?;
    ratios([p.vac_share_max_ppm, p.s1_key_ppm, p.other_charges_ppm])?;
    if !(0..=PPM).contains(&p.s1_key_ppm) {
        return Err("ratio");
    }
    scenario(&m.scenario)?;
    for v in &m.variants {
        scenario(v)?;
    }
    names(
        std::iter::once(m.scenario.code.as_str()).chain(m.variants.iter().map(|v| v.code.as_str())),
        "scenarioName",
    )?;
    ratios(m.rates.iter().flat_map(|r| r.weights.values().copied()))?;
    if m.rates.iter().any(|r| r.grade.trim().is_empty()) {
        return Err("grade");
    }
    non_negative(m.cohorts.iter().map(|c| c.headcount))?;
    non_negative(m.cohorts.iter().map(|c| c.level))?;
    non_negative(
        m.lines
            .iter()
            .flat_map(|l| [l.cm, l.app, l.td, l.tp, l.stage, l.eval, l.weeks]),
    )?;
    non_negative(m.rates.iter().flat_map(|r| [r.cm, r.td, r.tp]).flatten())?;
    non_negative(
        p.permanents
            .iter()
            .flat_map(|x| [x.payroll_cents, x.hourly_cents]),
    )?;
    let programs: BTreeSet<&str> = m.programs.iter().map(|p| p.code.as_str()).collect();
    if m.cohorts.iter().any(|c| !programs.contains(c.program.as_str()))
        || m.lines.iter().any(|l| !programs.contains(l.program.as_str()))
    {
        return Err("program");
    }
    if m.lines.iter().any(|l| l.curriculum.trim().is_empty()) {
        return Err("curriculumName");
    }
    // A cohort follows a curriculum that exists in its program.
    if m.cohorts.iter().any(|c| {
        !m.lines
            .iter()
            .any(|l| l.program == c.program && l.curriculum == c.curriculum)
    }) {
        return Err("curriculum");
    }
    texts(
        m.cohorts
            .iter()
            .flat_map(|c| [c.label.as_str(), c.curriculum.as_str()])
            .chain(m.lines.iter().flat_map(|l| [l.code.as_str(), l.label.as_str()]))
            .chain(m.programs.iter().map(|p| p.label.as_str()))
            .chain(m.lines.iter().map(|l| l.semester_cursus.as_str()))
            .chain(
                m.rates
                    .iter()
                    .flat_map(|r| [r.grade.as_str(), r.attachment.as_str()]),
            )
            .chain(m.variants.iter().map(|v| v.code.as_str()))
            .chain(std::iter::once(m.scenario.code.as_str())),
    )
}

pub fn check_nominal(m: &NomModel) -> Check {
    if m.assignments.len() > MAX_ITEMS || m.teachers.len() > MAX_ITEMS || m.cohorts.len() > 50 {
        return Err("tooMany");
    }
    let p = &m.params;
    non_negative([
        p.months_paid,
        p.hours_per_day,
        p.weeks_per_month,
        p.full_time_days,
        p.service_months,
        p.default_rate_cents,
        p.overtime_rate_cents,
        p.semesters_per_year,
        p.tuition_cents,
    ])?;
    non_negative(p.scenario_rates_cents.iter().copied())?;
    ratios([
        p.charges_ppm,
        p.under_service_ppm,
        p.overtime_threshold_ppm,
        p.target_perm_ppm,
        p.odd_salary_share_ppm,
        p.ras_rate_ppm,
    ])?;
    if p.months_paid > 24 || p.semesters_per_year < 1 {
        return Err("params");
    }
    non_negative(m.cohorts.iter().map(|c| c.headcount))?;
    non_negative(m.natures.iter().map(|n| n.size))?;
    if m.natures.len() > 50 {
        return Err("tooMany");
    }
    names(m.natures.iter().map(|n| n.code.as_str()), "natureName")?;
    non_negative(m.calendar.iter().map(|c| c.weeks))?;
    ratios(m.calendar.iter().map(|c| c.internship_weight_ppm))?;
    if m.calendar.len() > 24 || m.calendar.iter().any(|c| !month(&c.month)) {
        return Err("calendar");
    }
    let mut months: Vec<&str> = m.calendar.iter().map(|c| c.month.as_str()).collect();
    months.sort_unstable();
    months.dedup();
    if months.len() != m.calendar.len() {
        return Err("calendar");
    }
    non_negative(
        m.teachers
            .iter()
            .flat_map(|t| [t.monthly_cents, t.days_per_week])
            .chain(m.teachers.iter().filter_map(|t| t.hourly_cents)),
    )?;
    let natures: BTreeSet<&str> = m.natures.iter().map(|n| n.code.as_str()).collect();
    let years: BTreeSet<i64> = m.cohorts.iter().map(|c| c.year).collect();
    for a in &m.assignments {
        if a.hours < 0 || a.hours > MAX_CENTS {
            return Err("negative");
        }
        if !natures.iter().any(|n| n.eq_ignore_ascii_case(&a.nature)) {
            return Err("nature");
        }
        if !years.contains(&a.year) {
            return Err("year");
        }
        if a.group_from < 1 || a.group_to < a.group_from || a.semester < 1 {
            return Err("groups");
        }
    }
    texts(
        m.assignments
            .iter()
            .flat_map(|a| {
                [
                    a.id.as_str(),
                    a.module_code.as_str(),
                    a.module_label.as_str(),
                    a.element.as_str(),
                    a.teacher.as_str(),
                ]
            })
            .chain(
                m.teachers
                    .iter()
                    .flat_map(|t| [t.code.as_str(), t.grade.as_str(), t.contract.as_str()]),
            )
            .chain(m.cohorts.iter().map(|c| c.label.as_str()))
            .chain(m.natures.iter().map(|n| n.code.as_str())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::pedagogy_models::{nominative, statistical};

    #[test]
    fn demo_models_are_valid() {
        assert_eq!(check_stat(&statistical()), Ok(()));
        assert_eq!(check_nominal(&nominative()), Ok(()));
    }

    #[test]
    fn odd_values_are_refused() {
        let mut s = statistical();
        s.cohorts[0].headcount = -1;
        assert_eq!(check_stat(&s), Err("negative"));
        let mut s = statistical();
        s.params.s1_key_ppm = 1_500_000;
        assert_eq!(check_stat(&s), Err("ratio"));
        let mut n = nominative();
        n.assignments[0].nature = "XYZ".into();
        assert_eq!(check_nominal(&n), Err("nature"));
        let mut n = nominative();
        n.calendar[1].month = n.calendar[0].month.clone();
        assert_eq!(check_nominal(&n), Err("calendar"));
        let mut n = nominative();
        n.assignments[0].group_to = 0;
        assert_eq!(check_nominal(&n), Err("groups"));
    }

    #[test]
    fn edited_curricula_scenarios_and_natures_are_checked() {
        let mut s = statistical();
        s.cohorts[0].curriculum = "Inexistant".into();
        assert_eq!(check_stat(&s), Err("curriculum"));
        let mut s = statistical();
        s.lines[0].curriculum = " ".into();
        assert_eq!(check_stat(&s), Err("curriculumName"));
        let mut s = statistical();
        let mut v = s.scenario.clone();
        v.code = format!(" {} ", s.scenario.code.to_uppercase());
        s.variants.push(v);
        assert_eq!(check_stat(&s), Err("scenarioName"));
        let mut s = statistical();
        s.rates[0].grade = String::new();
        assert_eq!(check_stat(&s), Err("grade"));
        let mut n = nominative();
        let dup = n.natures[0].clone();
        n.natures.push(dup);
        assert_eq!(check_nominal(&n), Err("natureName"));
    }
}
