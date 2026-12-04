//! Statistical method (PRD §10.4, Santé reference workbook): hours of the
//! curriculum × groups → hours to deliver, vacataire share, vacations at the
//! retained rate, internships in sessions, surveillance and withholding tax.
//! Rules R-S01 to R-S35 of `RULES.md`.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::money::{allocate_largest_remainder, Money};

use super::{excel_round, hours_dec, int_of, money_dec, to_cents, to_hours, PedWarning, RasMethod};

fn ppm(x: i64) -> Decimal {
    Decimal::new(x, 6)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatProgram {
    pub code: String,
    pub label: String,
    /// Teachers per APP group (`eAPPMed`…).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub app_teachers: i64,
}

/// One grade of the vacataire rate grid (`02_Hypothèses!B37:I54`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RateRow {
    pub grade: String,
    pub attachment: String,
    /// Hourly rates in cents; `None` = « Non autorisé ».
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub cm: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub td: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub tp: Option<i64>,
    /// Weight of the grade by program code, in millionths.
    #[cfg_attr(feature = "ts", ts(type = "Record<string, number>"))]
    pub weights: BTreeMap<String, i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum InitiationMode {
    Sessions,
    Hours,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum PermanentMethod {
    /// Permanent hours × hourly cost of the program.
    HourlyCost,
    /// Payroll × share, spread over the permanent hours of the program.
    Payroll,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProgramPermanents {
    pub program: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub payroll_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hourly_cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatParams {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub td_size: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub tp_size: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub app_size: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub internship_size: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub students_per_supervisor: i64,
    /// 0 = one lecture group per cohort.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub amphi_capacity: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub opening_threshold: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_share_max_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub session_rate_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub sessions_per_week: i64,
    /// Hours per internship week, in ten-thousandths.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub hours_per_week: i64,
    /// Share of S1 for the « S1+S2 » lines.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub s1_key_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub surveillance_rate_cents: i64,
    pub ras_method: RasMethod,
    pub ras_on_internships: bool,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub other_charges_ppm: i64,
    pub initiation_mode: InitiationMode,
    pub permanents_included: bool,
    pub permanent_method: PermanentMethod,
    pub permanents: Vec<ProgramPermanents>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum BudgetSemester {
    #[default]
    S1,
    S2,
    /// Annual line, split by the S1 key.
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum InternshipNature {
    None,
    Programme,
    Initiation,
    Hours,
}

/// One line of a curriculum (`03_Maquettes`). Hours in ten-thousandths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CurriculumLine {
    pub program: String,
    pub curriculum: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub year: i64,
    /// Semester(s) of the cursus, as written (e.g. « 5+6 »).
    pub semester_cursus: String,
    pub semester: BudgetSemester,
    pub code: String,
    pub label: String,
    pub internship: bool,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub app: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub td: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub tp: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub stage: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub eval: i64,
    /// Internship weeks, in ten-thousandths.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub weeks: i64,
    pub nature: InternshipNature,
    /// Row of the imported sheet (traceability, invariant 8).
    pub source_row: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Cohort {
    pub label: String,
    pub program: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub level: i64,
    pub curriculum: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum RateMode {
    Average,
    Maximum,
}

/// Overrides of a scenario (`02_Hypothèses!B66:M66`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatScenario {
    pub code: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount_var_ppm: i64,
    /// Headcount cursor by program code.
    #[cfg_attr(feature = "ts", ts(type = "Record<string, number>"))]
    pub cursors_ppm: BTreeMap<String, i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_share_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub rate_var_ppm: i64,
    pub rate_mode: RateMode,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub internship_var_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub size_var_ppm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ras_rate_ppm: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatModel {
    pub programs: Vec<StatProgram>,
    pub params: StatParams,
    pub rates: Vec<RateRow>,
    pub lines: Vec<CurriculumLine>,
    pub cohorts: Vec<Cohort>,
    /// Active scenario: the one every report uses.
    pub scenario: StatScenario,
    /// Other scenarios, compared side by side with the active one (EX-D08).
    #[serde(default)]
    pub variants: Vec<StatScenario>,
}

/// Most scenarios kept besides the active one.
pub const MAX_VARIANTS: usize = 12;

/// Groups of a cohort for one semester (R-S08 to R-S10).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Groups {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub app: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub td: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub tp: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub internship: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub surveillance: i64,
}

/// One line of the engine: a cohort × a budget semester (`05_Moteur` bloc B).
/// Hours in ten-thousandths, amounts in cents; each total is the sum of its
/// rounded components.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatLine {
    pub cohort: String,
    pub program: String,
    pub curriculum: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub level: i64,
    /// `S1` or `S2`.
    pub semester: BudgetSemester,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub headcount: i64,
    pub groups: Groups,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cm_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub app_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub td_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub tp_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub teaching_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub surveillance_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub internship_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub programme_sessions: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub initiation_sessions: i64,
    /// Internships expressed in hours, converted to sessions (R-S19).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub converted_sessions: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub perm_hours: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_cm: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_app: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_td: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vac_tp: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vacations: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub converted_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub programme_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub initiation_cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub internships: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub surveillance: i64,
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
    /// Curriculum rows that feed this line (traceability).
    pub source_rows: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatRun {
    pub lines: Vec<StatLine>,
    pub warnings: Vec<PedWarning>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Cm,
    Td,
    Tp,
}

/// Retained rate of a program and kind, in currency units (R-S01, R-S02).
fn grid_rate(rates: &[RateRow], program: &str, kind: Kind, mode: RateMode) -> Option<Decimal> {
    let pick = |r: &RateRow| match kind {
        Kind::Cm => r.cm,
        Kind::Td => r.td,
        Kind::Tp => r.tp,
    };
    let weighted: Vec<(Decimal, Decimal)> = rates
        .iter()
        .filter_map(|r| {
            let rate = pick(r)?;
            let w = ppm(r.weights.get(program).copied().unwrap_or(0));
            Some((money_dec(rate), w))
        })
        .collect();
    match mode {
        RateMode::Maximum => weighted
            .iter()
            .filter(|(_, w)| *w > Decimal::ZERO)
            .map(|(r, _)| *r)
            .max(),
        RateMode::Average => {
            let den: Decimal = weighted.iter().map(|(_, w)| *w).sum();
            if den.is_zero() {
                return None;
            }
            let num: Decimal = weighted.iter().map(|(r, w)| *r * *w).sum();
            Some(num / den)
        }
    }
}

/// Groups by size with the opening threshold (R-S09).
fn by_size(headcount: i64, size: i64, size_var: Decimal, threshold: i64) -> i64 {
    if headcount <= 0 {
        return 0;
    }
    let s = excel_round(Decimal::from(size) * (Decimal::ONE + size_var));
    let s = int_of(s).max(1);
    let extra = i64::from(headcount % s >= threshold);
    (headcount / s + extra).max(1)
}

#[derive(Default)]
struct Hours {
    cm: Decimal,
    app: Decimal,
    td: Decimal,
    tp: Decimal,
    eval: Decimal,
    stage: Decimal,
    weeks_programme: Decimal,
    weeks_initiation: Decimal,
    rows: Vec<u32>,
}

/// Hours of the curriculum for a cohort and semester (bloc A, R-S05, R-S06).
fn block_a(model: &StatModel, c: &Cohort, semester: BudgetSemester) -> Hours {
    let key = ppm(model.params.s1_key_ppm);
    let key = if semester == BudgetSemester::S1 {
        key
    } else {
        Decimal::ONE - key
    };
    let mut h = Hours::default();
    for l in &model.lines {
        if l.program != c.program || l.curriculum != c.curriculum || l.year != c.level {
            continue;
        }
        let k = if l.semester == semester {
            Decimal::ONE
        } else if l.semester == BudgetSemester::Both {
            key
        } else {
            continue;
        };
        h.rows.push(l.source_row);
        h.cm += hours_dec(l.cm) * k;
        h.app += hours_dec(l.app) * k;
        h.td += hours_dec(l.td) * k;
        h.tp += hours_dec(l.tp) * k;
        h.eval += hours_dec(l.eval) * k;
        match l.nature {
            InternshipNature::Hours => h.stage += hours_dec(l.stage) * k,
            InternshipNature::Programme => h.weeks_programme += hours_dec(l.weeks) * k,
            InternshipNature::Initiation => h.weeks_initiation += hours_dec(l.weeks) * k,
            InternshipNature::None => {}
        }
    }
    h
}

/// Runs the statistical engine for the model's scenario.
pub fn run(model: &StatModel) -> StatRun {
    let p = &model.params;
    let s = &model.scenario;
    let mut warnings = Vec::new();
    let mut rates: BTreeMap<String, [Decimal; 3]> = BTreeMap::new();
    for prog in &model.programs {
        let mut r = [Decimal::ZERO; 3];
        for (i, kind) in [Kind::Cm, Kind::Td, Kind::Tp].into_iter().enumerate() {
            match grid_rate(&model.rates, &prog.code, kind, s.rate_mode) {
                Some(x) => r[i] = x * (Decimal::ONE + ppm(s.rate_var_ppm)),
                None => warnings.push(PedWarning::new(
                    "noRate",
                    format!("{} {:?}", prog.code, kind).to_uppercase(),
                    None,
                )),
            }
        }
        rates.insert(prog.code.clone(), r);
    }
    if s.vac_share_ppm > p.vac_share_max_ppm {
        warnings.push(PedWarning::new("vacShareAboveCap", s.code.clone(), None));
    }
    let share = ppm(s.vac_share_ppm);
    let ras_factor = p.ras_method.factor(ppm(s.ras_rate_ppm));
    let size_var = ppm(s.size_var_ppm);
    let stage_var = Decimal::ONE + ppm(s.internship_var_ppm);
    let session = money_dec(p.session_rate_cents);
    let spw = Decimal::from(p.sessions_per_week);
    let hpw = hours_dec(p.hours_per_week);

    let mut lines = Vec::new();
    // Permanent hours by program, for the payroll method (two passes).
    for c in &model.cohorts {
        let prog = model.programs.iter().find(|x| x.code == c.program);
        let Some(prog) = prog else {
            warnings.push(PedWarning::new("unknownProgram", c.label.clone(), None));
            continue;
        };
        let cursor = ppm(s.cursors_ppm.get(&c.program).copied().unwrap_or(0));
        let hc = excel_round(
            Decimal::from(c.headcount) * (Decimal::ONE + ppm(s.headcount_var_ppm)) * (Decimal::ONE + cursor),
        );
        let headcount = int_of(hc).max(0);
        if headcount == 0 {
            warnings.push(PedWarning::new("emptyCohort", c.label.clone(), None));
        }
        let r = rates.get(&c.program).copied().unwrap_or([Decimal::ZERO; 3]);
        for semester in [BudgetSemester::S1, BudgetSemester::S2] {
            let a = block_a(model, c, semester);
            let g = Groups {
                cm: if headcount == 0 {
                    0
                } else if p.amphi_capacity == 0 {
                    1
                } else {
                    (headcount + p.amphi_capacity - 1) / p.amphi_capacity
                },
                app: by_size(headcount, p.app_size, size_var, p.opening_threshold),
                td: by_size(headcount, p.td_size, size_var, p.opening_threshold),
                tp: by_size(headcount, p.tp_size, size_var, p.opening_threshold),
                internship: by_size(headcount, p.internship_size, size_var, p.opening_threshold),
                surveillance: by_size(
                    headcount,
                    p.students_per_supervisor,
                    Decimal::ZERO,
                    p.opening_threshold,
                ),
            };
            let d = |n: i64| Decimal::from(n);
            let cm = a.cm * d(g.cm);
            let app = a.app * d(g.app) * d(prog.app_teachers);
            let td = a.td * d(g.td);
            let tp = a.tp * d(g.tp);
            let teaching = cm + app + td + tp;
            let surv = a.eval * d(g.surveillance);
            let stage_h = a.stage * d(g.internship);
            let prog_sessions = a.weeks_programme * spw * d(g.internship);
            let init_sessions = a.weeks_initiation * spw * d(g.internship);
            let conv_sessions = if hpw.is_zero() {
                Decimal::ZERO
            } else {
                stage_h / hpw * spw
            };
            let vac = teaching * share;
            let vac_cm = cm * share * r[0];
            let vac_app = app * share * r[2];
            let vac_td = td * share * r[1];
            let vac_tp = tp * share * r[2];
            let conv_cost = conv_sessions * session * stage_var;
            let prog_cost = prog_sessions * session * stage_var;
            let init_cost = match p.initiation_mode {
                InitiationMode::Hours => a.weeks_initiation * hpw * d(g.internship) * session,
                InitiationMode::Sessions => init_sessions * session,
            } * stage_var;
            let vac_total = vac_cm + vac_app + vac_td + vac_tp;
            let intern = conv_cost + prog_cost + init_cost;
            let surv_cost = surv * money_dec(p.surveillance_rate_cents);
            let ras_base = vac_total
                + surv_cost
                + if p.ras_on_internships {
                    intern
                } else {
                    Decimal::ZERO
                };

            let mut l = StatLine {
                cohort: c.label.clone(),
                program: c.program.clone(),
                curriculum: c.curriculum.clone(),
                level: c.level,
                semester,
                headcount,
                groups: g,
                cm_hours: to_hours(cm),
                app_hours: to_hours(app),
                td_hours: to_hours(td),
                tp_hours: to_hours(tp),
                surveillance_hours: to_hours(surv),
                internship_hours: to_hours(stage_h),
                programme_sessions: to_hours(prog_sessions),
                initiation_sessions: to_hours(init_sessions),
                converted_sessions: to_hours(conv_sessions),
                vac_cm: to_cents(vac_cm),
                vac_app: to_cents(vac_app),
                vac_td: to_cents(vac_td),
                vac_tp: to_cents(vac_tp),
                converted_cost: to_cents(conv_cost),
                programme_cost: to_cents(prog_cost),
                initiation_cost: to_cents(init_cost),
                surveillance: to_cents(surv_cost),
                ras: to_cents(ras_base * ras_factor),
                source_rows: a.rows,
                ..StatLine::default()
            };
            l.teaching_hours = l.cm_hours + l.app_hours + l.td_hours + l.tp_hours;
            l.vac_hours = to_hours(vac);
            l.perm_hours = l.teaching_hours - l.vac_hours;
            l.vacations = l.vac_cm + l.vac_app + l.vac_td + l.vac_tp;
            l.internships = l.converted_cost + l.programme_cost + l.initiation_cost;
            l.before_ras = l.vacations + l.internships + l.surveillance;
            l.other_charges = to_cents(money_dec(l.before_ras) * ppm(p.other_charges_ppm));
            l.variable_cost = l.before_ras + l.ras + l.other_charges;
            lines.push(l);
        }
    }
    // Permanents (R-S34): the payroll method spreads payroll × share over the
    // permanent hours of the program to the cent (largest remainder).
    if p.permanents_included {
        for pp in &p.permanents {
            let idx: Vec<usize> = (0..lines.len())
                .filter(|i| lines[*i].program == pp.program)
                .collect();
            match p.permanent_method {
                PermanentMethod::HourlyCost => {
                    for i in idx {
                        let l = &mut lines[i];
                        l.permanents = to_cents(hours_dec(l.perm_hours) * money_dec(pp.hourly_cents));
                    }
                }
                PermanentMethod::Payroll => {
                    let total = Money::from_cents(to_cents(money_dec(pp.payroll_cents) * ppm(pp.share_ppm)));
                    let weights: Vec<Decimal> =
                        idx.iter().map(|i| Decimal::from(lines[*i].perm_hours)).collect();
                    if weights.iter().all(Decimal::is_zero) {
                        continue;
                    }
                    if let Ok(parts) = allocate_largest_remainder(total, &weights) {
                        for (i, m) in idx.iter().zip(parts) {
                            lines[*i].permanents = m.cents();
                        }
                    }
                }
            }
        }
    }
    for l in &mut lines {
        l.full_cost = l.variable_cost + l.permanents;
    }
    StatRun { lines, warnings }
}
