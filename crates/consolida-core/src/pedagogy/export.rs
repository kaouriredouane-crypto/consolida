//! Excel export of the pedagogical budget (EX-PE72): sheets close to the
//! reference workbooks (parameters, curricula, headcounts, volumes, value,
//! summary), with values only and no formula.
//!
//! The core builds the cells; the interface translates the labels and writes
//! the file. Texts coming from a workbook are neutralised against formula
//! injection (CLAUDE.md §7). Teachers appear by code only.

use serde::{Deserialize, Serialize};

use super::nominal::{NomModel, NomRun};
use super::nominal_report::{dashboard, DashColumn, NomFilter};
use super::stat::{StatModel, StatRun};
use super::stat_report::{report, StatIndicators};

/// One cell, with its unit: the interface formats it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", content = "v", rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ExportCell {
    /// Text from the data (neutralised).
    Text(String),
    /// i18n key under `pedagogy.export.`.
    Label(String),
    /// Cents.
    Money(#[cfg_attr(feature = "ts", ts(type = "number"))] i64),
    /// Ten-thousandths of an hour.
    Hours(#[cfg_attr(feature = "ts", ts(type = "number"))] i64),
    /// Ten-thousandths of a unit (sessions, weeks, days).
    Count(#[cfg_attr(feature = "ts", ts(type = "number"))] i64),
    /// Millionths.
    Ratio(#[cfg_attr(feature = "ts", ts(type = "number"))] i64),
    /// Whole number (headcount, groups, year, source row).
    Int(#[cfg_attr(feature = "ts", ts(type = "number"))] i64),
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ExportSheet {
    /// i18n key under `pedagogy.export.sheets.`.
    pub key: String,
    pub header: Vec<ExportCell>,
    pub rows: Vec<Vec<ExportCell>>,
}

/// Neutralises a text that a spreadsheet could read as a formula.
pub fn neutralise(text: &str) -> String {
    match text.chars().next() {
        Some('=' | '+' | '-' | '@' | '\t' | '\r') => format!("'{text}"),
        _ => text.to_owned(),
    }
}

fn text(s: &str) -> ExportCell {
    ExportCell::Text(neutralise(s))
}

fn label(key: &str) -> ExportCell {
    ExportCell::Label(key.to_owned())
}

fn col(key: &str) -> ExportCell {
    ExportCell::Label(format!("cols.{key}"))
}

fn yes(b: bool) -> ExportCell {
    label(if b { "yes" } else { "no" })
}

/// Code of an enum, as serialised (`S1`, `PERMANENT`…).
fn code<T: Serialize>(v: &T) -> ExportCell {
    match serde_json::to_value(v) {
        Ok(serde_json::Value::String(s)) => text(&s),
        _ => ExportCell::Empty,
    }
}

fn sheet(key: &str, header: &[&str], rows: Vec<Vec<ExportCell>>) -> ExportSheet {
    ExportSheet {
        key: key.to_owned(),
        header: header.iter().map(|k| col(k)).collect(),
        rows,
    }
}

/// `param` / `value` rows.
fn params(rows: Vec<(&str, ExportCell)>) -> ExportSheet {
    sheet(
        "params",
        &["param", "value"],
        rows.into_iter()
            .map(|(k, v)| vec![label(&format!("params.{k}")), v])
            .collect(),
    )
}

/// Workbook of the statistical method.
pub fn stat_book(model: &StatModel, run: &StatRun) -> Vec<ExportSheet> {
    use ExportCell::{Count, Hours, Int, Money, Ratio};
    let p = &model.params;
    let s = &model.scenario;
    let prm = vec![
        ("tdSize", Int(p.td_size)),
        ("tpSize", Int(p.tp_size)),
        ("appSize", Int(p.app_size)),
        ("internshipSize", Int(p.internship_size)),
        ("studentsPerSupervisor", Int(p.students_per_supervisor)),
        ("amphiCapacity", Int(p.amphi_capacity)),
        ("openingThreshold", Int(p.opening_threshold)),
        ("vacShareMax", Ratio(p.vac_share_max_ppm)),
        ("sessionRate", Money(p.session_rate_cents)),
        ("sessionsPerWeek", Int(p.sessions_per_week)),
        ("hoursPerWeek", Hours(p.hours_per_week)),
        ("s1Key", Ratio(p.s1_key_ppm)),
        ("surveillanceRate", Money(p.surveillance_rate_cents)),
        ("rasMethod", code(&p.ras_method)),
        ("rasOnInternships", yes(p.ras_on_internships)),
        ("otherCharges", Ratio(p.other_charges_ppm)),
        ("initiationMode", code(&p.initiation_mode)),
        ("permanentsIncluded", yes(p.permanents_included)),
        ("permanentMethod", code(&p.permanent_method)),
        ("scenario", text(&s.code)),
        ("headcountVar", Ratio(s.headcount_var_ppm)),
        ("vacShare", Ratio(s.vac_share_ppm)),
        ("rateVar", Ratio(s.rate_var_ppm)),
        ("rateMode", code(&s.rate_mode)),
        ("internshipVar", Ratio(s.internship_var_ppm)),
        ("sizeVar", Ratio(s.size_var_ppm)),
        ("rasRate", Ratio(s.ras_rate_ppm)),
    ];
    let programs = sheet(
        "programs",
        &[
            "program",
            "label",
            "appTeachers",
            "cursor",
            "payroll",
            "share",
            "hourly",
        ],
        model
            .programs
            .iter()
            .map(|g| {
                let perm = p.permanents.iter().find(|x| x.program == g.code);
                vec![
                    text(&g.code),
                    text(&g.label),
                    Int(g.app_teachers),
                    s.cursors_ppm
                        .get(&g.code)
                        .map_or(ExportCell::Empty, |v| Ratio(*v)),
                    perm.map_or(ExportCell::Empty, |x| Money(x.payroll_cents)),
                    perm.map_or(ExportCell::Empty, |x| Ratio(x.share_ppm)),
                    perm.map_or(ExportCell::Empty, |x| Money(x.hourly_cents)),
                ]
            })
            .collect(),
    );
    let codes: Vec<&str> = model.programs.iter().map(|g| g.code.as_str()).collect();
    let mut rate_header = vec![col("grade"), col("attachment"), col("cm"), col("td"), col("tp")];
    rate_header.extend(codes.iter().map(|c| text(c)));
    let opt = |v: Option<i64>| v.map_or(label("notAllowed"), Money);
    let rates = ExportSheet {
        key: "rates".to_owned(),
        header: rate_header,
        rows: model
            .rates
            .iter()
            .map(|r| {
                let mut row = vec![
                    text(&r.grade),
                    text(&r.attachment),
                    opt(r.cm),
                    opt(r.td),
                    opt(r.tp),
                ];
                row.extend(
                    codes
                        .iter()
                        .map(|c| r.weights.get(*c).map_or(ExportCell::Empty, |w| Ratio(*w))),
                );
                row
            })
            .collect(),
    };
    let curricula = sheet(
        "curricula",
        &[
            "program",
            "curriculum",
            "year",
            "semesterCursus",
            "semester",
            "code",
            "label",
            "internship",
            "cm",
            "app",
            "td",
            "tp",
            "stage",
            "eval",
            "weeks",
            "nature",
            "sourceRow",
        ],
        model
            .lines
            .iter()
            .map(|l| {
                vec![
                    text(&l.program),
                    text(&l.curriculum),
                    Int(l.year),
                    text(&l.semester_cursus),
                    code(&l.semester),
                    text(&l.code),
                    text(&l.label),
                    yes(l.internship),
                    Hours(l.cm),
                    Hours(l.app),
                    Hours(l.td),
                    Hours(l.tp),
                    Hours(l.stage),
                    Hours(l.eval),
                    Count(l.weeks),
                    code(&l.nature),
                    Int(i64::from(l.source_row)),
                ]
            })
            .collect(),
    );
    let headcounts = sheet(
        "headcounts",
        &["cohort", "program", "level", "curriculum", "headcount"],
        model
            .cohorts
            .iter()
            .map(|c| {
                vec![
                    text(&c.label),
                    text(&c.program),
                    Int(c.level),
                    text(&c.curriculum),
                    Int(c.headcount),
                ]
            })
            .collect(),
    );
    let key = |l: &super::stat::StatLine| vec![text(&l.cohort), text(&l.program), code(&l.semester)];
    let volumes = sheet(
        "volumes",
        &[
            "cohort",
            "program",
            "semester",
            "headcount",
            "groupsCm",
            "groupsApp",
            "groupsTd",
            "groupsTp",
            "groupsInternship",
            "cmHours",
            "appHours",
            "tdHours",
            "tpHours",
            "teachingHours",
            "surveillanceHours",
            "internshipHours",
            "programmeSessions",
            "initiationSessions",
            "convertedSessions",
            "vacHours",
            "permHours",
        ],
        run.lines
            .iter()
            .map(|l| {
                let mut row = key(l);
                row.extend([
                    Int(l.headcount),
                    Int(l.groups.cm),
                    Int(l.groups.app),
                    Int(l.groups.td),
                    Int(l.groups.tp),
                    Int(l.groups.internship),
                    Hours(l.cm_hours),
                    Hours(l.app_hours),
                    Hours(l.td_hours),
                    Hours(l.tp_hours),
                    Hours(l.teaching_hours),
                    Hours(l.surveillance_hours),
                    Hours(l.internship_hours),
                    Count(l.programme_sessions),
                    Count(l.initiation_sessions),
                    Count(l.converted_sessions),
                    Hours(l.vac_hours),
                    Hours(l.perm_hours),
                ]);
                row
            })
            .collect(),
    );
    let value = sheet(
        "value",
        &[
            "cohort",
            "program",
            "semester",
            "vacCm",
            "vacApp",
            "vacTd",
            "vacTp",
            "vacations",
            "convertedCost",
            "programmeCost",
            "initiationCost",
            "internships",
            "surveillance",
            "beforeRas",
            "ras",
            "otherCharges",
            "variableCost",
            "permanents",
            "fullCost",
        ],
        run.lines
            .iter()
            .map(|l| {
                let mut row = key(l);
                row.extend(
                    [
                        l.vac_cm,
                        l.vac_app,
                        l.vac_td,
                        l.vac_tp,
                        l.vacations,
                        l.converted_cost,
                        l.programme_cost,
                        l.initiation_cost,
                        l.internships,
                        l.surveillance,
                        l.before_ras,
                        l.ras,
                        l.other_charges,
                        l.variable_cost,
                        l.permanents,
                        l.full_cost,
                    ]
                    .map(Money),
                );
                row
            })
            .collect(),
    );
    let rep = report(model, run);
    let summary = sheet(
        "summary",
        &[
            "program",
            "headcount",
            "teachingHours",
            "vacHours",
            "permHours",
            "vacations",
            "internships",
            "ras",
            "otherCharges",
            "variableCost",
            "permanents",
            "fullCost",
            "costPerStudent",
            "fullCostPerStudent",
            "hourCost",
            "hoursPerStudent",
            "vacShare",
        ],
        rep.programs
            .iter()
            .map(|g| {
                let i: &StatIndicators = &g.indicators;
                vec![
                    match &g.program {
                        Some(c) => text(c),
                        None => label("total"),
                    },
                    Int(i.headcount),
                    Hours(i.teaching_hours),
                    Hours(i.vac_hours),
                    Hours(i.perm_hours),
                    Money(i.vacations),
                    Money(i.internships),
                    Money(i.ras),
                    Money(i.other_charges),
                    Money(i.variable_cost),
                    Money(i.permanents),
                    Money(i.full_cost),
                    Money(i.cost_per_student),
                    Money(i.full_cost_per_student),
                    Money(i.hour_cost),
                    Hours(i.hours_per_student),
                    Ratio(i.vac_share_ppm),
                ]
            })
            .collect(),
    );
    vec![
        params(prm),
        programs,
        rates,
        curricula,
        headcounts,
        volumes,
        value,
        summary,
    ]
}

fn dash_rows(cash: &DashColumn, valued: &DashColumn) -> Vec<Vec<ExportCell>> {
    use ExportCell::{Hours, Int, Money, Ratio};
    type Get = fn(&DashColumn) -> ExportCell;
    let rows: [(&str, Get); 18] = [
        ("hours", |c| Hours(c.hours)),
        ("permHours", |c| Hours(c.perm_hours)),
        ("vacHours", |c| Hours(c.vac_hours)),
        ("directorHours", |c| Hours(c.director_hours)),
        ("vacCost", |c| Money(c.vac_cost)),
        ("permanents", |c| Money(c.permanents)),
        ("cost", |c| Money(c.cost)),
        ("rasIncluded", |c| Money(c.ras_included)),
        ("students", |c| Int(c.students)),
        ("hoursPerStudent", |c| Hours(c.hours_per_student)),
        ("costPerStudent", |c| Money(c.cost_per_student)),
        ("costPerHour", |c| Money(c.cost_per_hour)),
        ("permHoursShare", |c| Ratio(c.perm_hours_share_ppm)),
        ("permValueShare", |c| Ratio(c.perm_value_share_ppm)),
        ("target", |c| Ratio(c.target_ppm)),
        ("revenue", |c| Money(c.revenue)),
        ("margin", |c| Money(c.margin)),
        ("marginRate", |c| Ratio(c.margin_rate_ppm)),
    ];
    rows.iter()
        .map(|(k, get)| vec![col(k), get(cash), get(valued)])
        .collect()
}

/// Workbook of the nominative method.
pub fn nominal_book(model: &NomModel, run: &NomRun) -> Vec<ExportSheet> {
    use ExportCell::{Count, Hours, Int, Money, Ratio};
    let p = &model.params;
    let mut prm = vec![
        ("monthsPaid", Int(p.months_paid)),
        ("charges", Ratio(p.charges_ppm)),
        ("hoursPerDay", Hours(p.hours_per_day)),
        ("weeksPerMonth", Int(p.weeks_per_month)),
        ("fullTimeDays", Int(p.full_time_days)),
        ("serviceMonths", Int(p.service_months)),
        ("defaultRate", Money(p.default_rate_cents)),
        ("overtimeRate", Money(p.overtime_rate_cents)),
        ("underService", Ratio(p.under_service_ppm)),
        ("overtimeThreshold", Ratio(p.overtime_threshold_ppm)),
        ("targetPerm", Ratio(p.target_perm_ppm)),
        ("semestersPerYear", Int(p.semesters_per_year)),
        ("directorAsPermanent", yes(p.director_as_permanent)),
        ("oddSalaryShare", Ratio(p.odd_salary_share_ppm)),
        ("rasRate", Ratio(p.ras_rate_ppm)),
        ("tuition", Money(p.tuition_cents)),
    ];
    prm.extend(p.scenario_rates_cents.iter().map(|r| ("scenarioRate", Money(*r))));
    let headcounts = sheet(
        "headcounts",
        &["year", "cohort", "active", "headcount"],
        model
            .cohorts
            .iter()
            .map(|c| vec![Int(c.year), text(&c.label), yes(c.active), Int(c.headcount)])
            .collect(),
    );
    let calendar = sheet(
        "calendar",
        &["month", "weeks", "parity", "internshipWeight"],
        model
            .calendar
            .iter()
            .map(|m| {
                vec![
                    text(&m.month),
                    Count(m.weeks),
                    code(&m.parity),
                    Ratio(m.internship_weight_ppm),
                ]
            })
            .collect(),
    );
    let teachers = sheet(
        "teachers",
        &[
            "teacher",
            "status",
            "grade",
            "contract",
            "start",
            "monthly",
            "hourly",
            "daysPerWeek",
        ],
        model
            .teachers
            .iter()
            .map(|t| {
                vec![
                    text(&t.code),
                    code(&t.status),
                    text(&t.grade),
                    text(&t.contract),
                    t.start.as_deref().map_or(ExportCell::Empty, text),
                    Money(t.monthly_cents),
                    t.hourly_cents.map_or(ExportCell::Empty, Money),
                    Count(t.days_per_week),
                ]
            })
            .collect(),
    );
    let months: Vec<&str> = model.calendar.iter().map(|m| m.month.as_str()).collect();
    let line_key = |l: &super::nominal::NomLine| {
        vec![
            text(&l.id),
            Int(l.year),
            Int(l.semester),
            text(&l.module),
            text(&l.element),
            text(&l.nature),
            code(&l.status),
            text(&l.teacher),
        ]
    };
    let base = [
        "id", "year", "semester", "module", "element", "nature", "status", "teacher",
    ];
    let with_months = |cols: &[&str]| {
        let mut h: Vec<ExportCell> = base.iter().chain(cols).map(|k| col(k)).collect();
        h.extend(months.iter().map(|m| text(m)));
        h
    };
    let volumes = ExportSheet {
        key: "volumes".to_owned(),
        header: with_months(&[
            "groups",
            "groupsAssured",
            "curriculumHours",
            "hours",
            "permHours",
            "vacHours",
            "directorHours",
        ]),
        rows: run
            .lines
            .iter()
            .map(|l| {
                let mut row = line_key(l);
                row.extend([
                    Int(l.groups),
                    Int(l.groups_assured),
                    Hours(l.curriculum_hours),
                    Hours(l.hours),
                    Hours(l.perm_hours),
                    Hours(l.vac_hours),
                    Hours(l.director_hours),
                ]);
                row.extend(l.months.iter().map(|h| Hours(*h)));
                row
            })
            .collect(),
    };
    let value = ExportSheet {
        key: "value".to_owned(),
        header: with_months(&["rate", "vacCost", "permCost", "total"]),
        rows: run
            .lines
            .iter()
            .map(|l| {
                let mut row = line_key(l);
                row.extend([
                    Money(l.rate_cents),
                    Money(l.vac_cost),
                    Money(l.perm_cost),
                    Money(l.total),
                ]);
                row.extend(l.month_costs.iter().map(|c| Money(*c)));
                row
            })
            .collect(),
    };
    let permanents = sheet(
        "permanents",
        &[
            "teacher",
            "contract",
            "start",
            "monthly",
            "daysPerWeek",
            "annualCost",
            "contractHours",
            "hourlyCost",
            "teachingHours",
            "offTeachingHours",
            "teachingShare",
            "serviceStatus",
            "offTeachingValue",
            "overtimeValue",
        ],
        run.permanents
            .iter()
            .map(|r| {
                vec![
                    text(&r.code),
                    text(&r.contract),
                    text(&r.start),
                    Money(r.monthly_cents),
                    Count(r.days_per_week),
                    Money(r.annual_cost),
                    Hours(r.contract_hours),
                    Money(r.hourly_cost),
                    Hours(r.teaching_hours),
                    Hours(r.off_teaching_hours),
                    Ratio(r.teaching_share_ppm),
                    code(&r.status),
                    Money(r.off_teaching_value),
                    Money(r.overtime_value),
                ]
            })
            .collect(),
    );
    let vacataires = sheet(
        "vacataires",
        &[
            "teacher",
            "netRate",
            "hours",
            "amount",
            "ras",
            "costShare",
            "hoursShare",
        ],
        run.vacataires
            .iter()
            .map(|r| {
                vec![
                    text(&r.code),
                    Money(r.net_rate_cents),
                    Hours(r.hours),
                    Money(r.amount),
                    Money(r.ras),
                    Ratio(r.cost_share_ppm),
                    Ratio(r.hours_share_ppm),
                ]
            })
            .collect(),
    );
    let dash = dashboard(
        model,
        run,
        NomFilter {
            year: None,
            semester: None,
        },
    );
    let summary = sheet(
        "summary",
        &["indicator", "cash", "valued"],
        dash_rows(&dash.cash, &dash.valued),
    );
    vec![
        params(prm),
        headcounts,
        calendar,
        teachers,
        volumes,
        value,
        permanents,
        vacataires,
        summary,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pedagogy::{nominal, stat};

    #[test]
    fn formulas_are_neutralised() {
        assert_eq!(neutralise("=SUM(A1)"), "'=SUM(A1)");
        assert_eq!(neutralise("+33"), "'+33");
        assert_eq!(neutralise("-x"), "'-x");
        assert_eq!(neutralise("@cmd"), "'@cmd");
        assert_eq!(neutralise("\tA"), "'\tA");
        assert_eq!(neutralise("Médecine"), "Médecine");
        assert_eq!(text("=1+1"), ExportCell::Text("'=1+1".into()));
    }

    fn money_sum(sheet: &ExportSheet, col: usize) -> i64 {
        sheet
            .rows
            .iter()
            .map(|r| match r[col] {
                ExportCell::Money(v) => v,
                _ => 0,
            })
            .sum()
    }

    #[test]
    fn stat_book_lines_add_up_to_the_summary() {
        let model = crate::demo::pedagogy_models::statistical();
        let run = stat::run(&model);
        let book = stat_book(&model, &run);
        let keys: Vec<&str> = book.iter().map(|s| s.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "params",
                "programs",
                "rates",
                "curricula",
                "headcounts",
                "volumes",
                "value",
                "summary"
            ]
        );
        for s in &book {
            assert!(s.rows.iter().all(|r| r.len() == s.header.len()), "{}", s.key);
        }
        let value = &book[6];
        let summary = &book[7];
        let total = summary
            .rows
            .iter()
            .find(|r| r[0] == label("total"))
            .expect("pole row");
        // Full cost: Σ engine lines = pole total.
        assert_eq!(ExportCell::Money(money_sum(value, 18)), total[11]);
        assert_eq!(value.rows.len(), run.lines.len());
    }

    #[test]
    fn nominal_book_has_one_row_per_line_and_month_columns() {
        let model = crate::demo::pedagogy_models::nominative();
        let run = nominal::run(&model);
        let book = nominal_book(&model, &run);
        for s in &book {
            assert!(s.rows.iter().all(|r| r.len() == s.header.len()), "{}", s.key);
        }
        let value = book.iter().find(|s| s.key == "value").expect("value");
        assert_eq!(value.rows.len(), run.lines.len());
        let total: i64 = run.lines.iter().map(|l| l.total).sum();
        assert_eq!(money_sum(value, 11), total);
        // Teachers by code only: no column of names.
        let teachers = book.iter().find(|s| s.key == "teachers").expect("teachers");
        assert!(!teachers.header.contains(&col("name")));
    }
}
