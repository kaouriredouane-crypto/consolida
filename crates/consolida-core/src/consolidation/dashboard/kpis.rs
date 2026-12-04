//! EX-D07 (first version): sector indicators computed from the statement
//! lines and the activity drivers already imported. Transversal indicators
//! are computed on the whole perimeter, sector indicators on the entities
//! of the perimeter that belong to that sector. Targets per entity and the
//! formula editor come with the KPI library (phase 7).

use std::collections::BTreeMap;

use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use super::super::allocate::driver_weight;
use super::super::analysis::variance_bps;
use super::super::dataset::{format_period, parse_period, Prepared};
use super::super::rows::Query;
use super::super::types::{Dim, EngineWarning};
use super::super::{consolidate, invalid};
use super::message::Headline;
use super::sources::{collect, SourceInfo};
use super::summary::{line_id, line_value};
use super::DashboardRequest;
use crate::error::AppError;
use crate::security::permissions::Scope;

/// Section of the transversal indicators (every sector).
pub const ALL_SECTORS: &str = "ALL";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum SectorKpiUnit {
    /// Basis points.
    Percent,
    /// Cents per unit of a driver.
    MoneyPerUnit,
    /// Hundredths of a unit (days, hours per student…).
    Quantity,
}

/// A term of a formula, read on the sector's figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Term {
    /// Statement line (`F:…`, `S:…`); `true`: read as a magnitude.
    Line(&'static str, bool),
    /// Revenue and other income.
    Income,
    /// Every charge: income minus net result (system lines included).
    Charges,
    /// Driver quantity (hundredths).
    Driver(&'static str),
    /// Bed capacity: beds × calendar days of each month (hundredths).
    BedDays,
}

/// `numerator / denominator`, in the unit of the indicator.
struct Def {
    code: &'static str,
    sector: &'static str,
    unit: SectorKpiUnit,
    num: Term,
    den: Term,
    better_up: bool,
}

/// The catalog of this version (definitions in the i18n files: formula,
/// reading and methodological source of each code).
const CATALOG: [Def; 15] = [
    Def {
        code: "GROSS_MARGIN",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        num: Term::Line("S:GROSS_MARGIN", false),
        den: Term::Line("F:REVENUE", false),
        better_up: true,
    },
    Def {
        code: "EBITDA_MARGIN",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        num: Term::Line("S:EBITDA", false),
        den: Term::Line("F:REVENUE", false),
        better_up: true,
    },
    Def {
        code: "OPERATING_MARGIN",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        num: Term::Line("S:OPERATING_RESULT", false),
        den: Term::Line("F:REVENUE", false),
        better_up: true,
    },
    Def {
        code: "PAYROLL_RATIO",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        num: Term::Line("F:PERSONNEL", true),
        den: Term::Line("F:REVENUE", false),
        better_up: false,
    },
    Def {
        code: "EXTERNAL_RATIO",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        num: Term::Line("F:EXTERNAL", true),
        den: Term::Line("F:REVENUE", false),
        better_up: false,
    },
    Def {
        code: "COST_COVERAGE",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        num: Term::Income,
        den: Term::Charges,
        better_up: true,
    },
    Def {
        code: "REVENUE_PER_STUDENT",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::MoneyPerUnit,
        num: Term::Line("F:REVENUE", false),
        den: Term::Driver("STUDENTS"),
        better_up: true,
    },
    Def {
        code: "COST_PER_STUDENT",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::MoneyPerUnit,
        num: Term::Charges,
        den: Term::Driver("STUDENTS"),
        better_up: false,
    },
    Def {
        code: "PAYROLL_PER_STUDENT",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::MoneyPerUnit,
        num: Term::Line("F:PERSONNEL", true),
        den: Term::Driver("STUDENTS"),
        better_up: false,
    },
    Def {
        code: "PAYROLL_PER_HOUR",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::MoneyPerUnit,
        num: Term::Line("F:PERSONNEL", true),
        den: Term::Driver("TEACHING_HOURS"),
        better_up: false,
    },
    Def {
        code: "HOURS_PER_STUDENT",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Quantity,
        num: Term::Driver("TEACHING_HOURS"),
        den: Term::Driver("STUDENTS"),
        better_up: true,
    },
    Def {
        code: "OCCUPANCY",
        sector: "HEALTH",
        unit: SectorKpiUnit::Percent,
        num: Term::Driver("PATIENT_DAYS"),
        den: Term::BedDays,
        better_up: true,
    },
    Def {
        code: "AVERAGE_STAY",
        sector: "HEALTH",
        unit: SectorKpiUnit::Quantity,
        num: Term::Driver("PATIENT_DAYS"),
        den: Term::Driver("ADMISSIONS"),
        better_up: false,
    },
    Def {
        code: "REVENUE_PER_DAY",
        sector: "HEALTH",
        unit: SectorKpiUnit::MoneyPerUnit,
        num: Term::Line("F:REVENUE", false),
        den: Term::Driver("PATIENT_DAYS"),
        better_up: true,
    },
    Def {
        code: "COST_PER_DAY",
        sector: "HEALTH",
        unit: SectorKpiUnit::MoneyPerUnit,
        num: Term::Charges,
        den: Term::Driver("PATIENT_DAYS"),
        better_up: false,
    },
];

/// One indicator, computed for the reference and the compared version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiValue {
    pub code: String,
    pub unit: SectorKpiUnit,
    /// Driver of the denominator (unit of a `MONEY_PER_UNIT` value).
    pub per: Option<String>,
    /// Statement lines and drivers the formula reads (indicator card).
    pub inputs: Vec<String>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub reference: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub compare: Option<i64>,
    /// `compare − reference`, in the unit of the indicator.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub variance: Option<i64>,
    /// Relative variance (not for percentages, read in points).
    pub variance_bps: Option<i32>,
    pub better_up: bool,
    pub favorable: bool,
    #[cfg_attr(feature = "ts", ts(type = "(number | null)[]"))]
    pub spark_reference: Vec<Option<i64>>,
    #[cfg_attr(feature = "ts", ts(type = "(number | null)[]"))]
    pub spark_compare: Vec<Option<i64>>,
}

/// Indicators of a sector, on the entities of the perimeter in that sector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiSection {
    /// `ALL` or a sector code.
    pub sector: String,
    pub entities: Vec<String>,
    pub kpis: Vec<KpiValue>,
    /// Indicators of the sector that cannot be computed, with the drivers
    /// to import first.
    pub unavailable: Vec<(String, Vec<String>)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiReport {
    pub currency: String,
    pub reference: String,
    pub compare: String,
    /// Months of the sparklines (the fiscal year, at most 12).
    pub spark_periods: Vec<String>,
    pub sections: Vec<KpiSection>,
    pub headline: Headline,
    pub warnings: Vec<EngineWarning>,
    pub sources: SourceInfo,
}

/// Line id → cents, for the reference and the compared version.
type Lines = [BTreeMap<String, i64>; 2];

fn days_in_month(n: i32) -> i64 {
    let (y, m) = (n.div_euclid(12), n.rem_euclid(12) + 1);
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn round(x: Decimal) -> Option<i64> {
    i64::try_from(x.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)).ok()
}

/// `num / den` scaled: basis points, cents per unit (driver quantities are
/// in hundredths) or hundredths of a unit.
fn divide(unit: SectorKpiUnit, num: Decimal, den: Decimal) -> Option<i64> {
    if den.is_zero() {
        return None;
    }
    let scale = match unit {
        SectorKpiUnit::Percent => 10_000,
        SectorKpiUnit::MoneyPerUnit | SectorKpiUnit::Quantity => 100,
    };
    round(num.checked_mul(Decimal::from(scale))? / den)
}

fn drivers_of(d: &Def) -> Vec<&'static str> {
    [d.num, d.den]
        .into_iter()
        .filter_map(|t| match t {
            Term::Driver(code) => Some(code),
            Term::BedDays => Some("BEDS"),
            _ => None,
        })
        .collect()
}

fn inputs_of(d: &Def) -> Vec<String> {
    [d.num, d.den]
        .into_iter()
        .flat_map(|t| match t {
            Term::Line(l, _) => vec![l.to_owned()],
            Term::Income => vec!["F:REVENUE".to_owned(), "F:OTHER_INCOME".to_owned()],
            Term::Charges => vec![
                "F:REVENUE".to_owned(),
                "F:OTHER_INCOME".to_owned(),
                "S:NET_RESULT".to_owned(),
            ],
            Term::Driver(c) => vec![format!("D:{c}")],
            Term::BedDays => vec!["D:BEDS".to_owned()],
        })
        .collect()
}

/// Figures of one group of BUs (the perimeter, or a sector of it).
struct Group<'a> {
    data: &'a Prepared,
    versions: [u16; 2],
    bus: Vec<u32>,
    totals: Lines,
    monthly: BTreeMap<i32, Lines>,
}

impl Group<'_> {
    fn line(lines: &BTreeMap<String, i64>, id: &str, magnitude: bool) -> i64 {
        // `S:GROSS_MARGIN`: revenue and other income less purchases.
        let v = if id == "S:GROSS_MARGIN" {
            ["F:REVENUE", "F:OTHER_INCOME", "F:PURCHASES"]
                .iter()
                .fold(0i64, |acc, l| acc.saturating_add(line_value(lines, l)))
        } else {
            line_value(lines, id)
        };
        if magnitude {
            v.saturating_abs()
        } else {
            v
        }
    }

    fn driver(&self, v: usize, code: &str, months: (i32, i32)) -> Option<Decimal> {
        let d = *self.data.driver_ix.get(code)?;
        let q: Decimal = self
            .bus
            .iter()
            .map(|bu| driver_weight(self.data, self.versions[v], *bu, d, months))
            .sum();
        Some(q)
    }

    fn bed_days(&self, v: usize, months: (i32, i32)) -> Option<Decimal> {
        let mut total = Decimal::ZERO;
        for m in months.0..=months.1 {
            total += self.driver(v, "BEDS", (m, m))? * Decimal::from(days_in_month(m));
        }
        Some(total)
    }

    fn term(&self, t: Term, v: usize, lines: &BTreeMap<String, i64>, months: (i32, i32)) -> Option<Decimal> {
        let income = |l: &BTreeMap<String, i64>| {
            line_value(l, "F:REVENUE").saturating_add(line_value(l, "F:OTHER_INCOME"))
        };
        Some(match t {
            Term::Line(id, magnitude) => Decimal::from(Self::line(lines, id, magnitude)),
            Term::Income => Decimal::from(income(lines)),
            Term::Charges => Decimal::from(income(lines).saturating_sub(line_value(lines, "S:NET_RESULT"))),
            Term::Driver(code) => self.driver(v, code, months)?,
            Term::BedDays => self.bed_days(v, months)?,
        })
    }

    fn value(&self, d: &Def, v: usize, lines: &BTreeMap<String, i64>, months: (i32, i32)) -> Option<i64> {
        let num = self.term(d.num, v, lines, months)?;
        let den = self.term(d.den, v, lines, months)?;
        divide(d.unit, num, den)
    }

    fn has_driver(&self, code: &str) -> bool {
        let Some(&d) = self.data.driver_ix.get(code) else {
            return false;
        };
        let bus: std::collections::BTreeSet<u32> = self.bus.iter().copied().collect();
        self.data.drivers.iter().any(|f| {
            f.driver == d && self.versions.contains(&f.version) && bus.contains(&f.bu) && f.value != 0
        })
    }
}

/// Sector indicators of the dashboard filters (EX-D07, first version).
pub fn kpi_report(data: &Prepared, req: &DashboardRequest, scope: &Scope) -> Result<KpiReport, AppError> {
    if req.reference == req.compare {
        return Err(invalid("consolidation.errors.versions", req.compare.clone()));
    }
    let versions = vec![req.reference.clone(), req.compare.clone()];
    let q = Query::new(data, &req.query(versions.clone(), vec![]), scope)?;
    let (Some(&r), Some(&c)) = (q.versions.first(), q.versions.get(1)) else {
        return Err(invalid("consolidation.errors.versions", req.compare.clone()));
    };
    let fy_from = parse_period(&req.fiscal_from)
        .ok_or_else(|| invalid("consolidation.errors.period", req.fiscal_from.clone()))?;
    let fy_to = parse_period(&req.fiscal_to)
        .ok_or_else(|| invalid("consolidation.errors.period", req.fiscal_to.clone()))?
        .min(fy_from + 11);
    if fy_to < fy_from {
        return Err(invalid(
            "consolidation.errors.range",
            format!("{}..{}", req.fiscal_from, req.fiscal_to),
        ));
    }

    // Sector of each entity of the perimeter, from its BUs in the query.
    let sector_of = |bu: u32| -> String {
        data.bu_entity
            .get(bu as usize)
            .and_then(|e| data.entities.get(*e as usize))
            .map(|e| e.sector.clone())
            .unwrap_or_default()
    };
    let entity_code = |bu: u32| -> String {
        data.bu_entity
            .get(bu as usize)
            .and_then(|e| data.entities.get(*e as usize))
            .map(|e| e.code.clone())
            .unwrap_or_default()
    };
    let bus: Vec<u32> = q
        .bu_in
        .iter()
        .enumerate()
        .filter(|(_, inside)| **inside)
        .filter_map(|(i, _)| u32::try_from(i).ok())
        .collect();

    // Sums by sector: totals over the analysed months, monthly over the
    // fiscal year.
    let range = consolidate(
        data,
        &req.query(versions.clone(), vec![Dim::Entity, Dim::Family, Dim::Account]),
        scope,
    )?;
    let mut spark_query = req.query(
        versions,
        vec![Dim::Entity, Dim::Family, Dim::Account, Dim::Period],
    );
    spark_query.from = format_period(fy_from);
    spark_query.to = format_period(fy_to);
    let spark = consolidate(data, &spark_query, scope)?;
    let entity_sector: BTreeMap<String, String> = data
        .entities
        .iter()
        .map(|e| (e.code.clone(), e.sector.clone()))
        .collect();
    let mut totals: BTreeMap<String, Lines> = BTreeMap::new();
    for cell in &range.cells {
        let at = |i: usize| cell.key.get(i).cloned().unwrap_or_default();
        let id = line_id(&at(1), &at(2));
        let sector = entity_sector.get(&at(0)).cloned().unwrap_or_default();
        for key in [ALL_SECTORS.to_owned(), sector] {
            let lines = totals.entry(key).or_default();
            for (i, x) in cell.values.iter().take(2).enumerate() {
                let e = lines[i].entry(id.clone()).or_default();
                *e = e.saturating_add(*x);
            }
        }
    }
    let mut monthly: BTreeMap<String, BTreeMap<i32, Lines>> = BTreeMap::new();
    let mut last_compare: Option<i32> = None;
    for cell in &spark.cells {
        let at = |i: usize| cell.key.get(i).cloned().unwrap_or_default();
        let Some(m) = parse_period(&at(3)) else {
            continue;
        };
        let id = line_id(&at(1), &at(2));
        let sector = entity_sector.get(&at(0)).cloned().unwrap_or_default();
        for key in [ALL_SECTORS.to_owned(), sector] {
            let lines = monthly.entry(key).or_default().entry(m).or_default();
            for (i, x) in cell.values.iter().take(2).enumerate() {
                let e = lines[i].entry(id.clone()).or_default();
                *e = e.saturating_add(*x);
            }
        }
        if cell.values.get(1).is_some_and(|v| *v != 0) {
            last_compare = last_compare.max(Some(m));
        }
    }
    let compare_is_actual = data
        .settings
        .versions
        .iter()
        .any(|v| v.code == req.compare && v.kind == "REALISE");
    let last_compare = if compare_is_actual { last_compare } else { None };
    let months: Vec<i32> = (fy_from..=fy_to).collect();

    // Sections: transversal first, then each sector present in the
    // perimeter that has indicators in the catalog.
    let mut sectors: Vec<String> = vec![ALL_SECTORS.to_owned()];
    for bu in &bus {
        let s = sector_of(*bu);
        if CATALOG.iter().any(|d| d.sector == s) && !sectors.contains(&s) {
            sectors.push(s);
        }
    }
    let empty = Lines::default();
    let mut sections = Vec::new();
    for sector in sectors {
        let group_bus: Vec<u32> = bus
            .iter()
            .copied()
            .filter(|b| sector == ALL_SECTORS || sector_of(*b) == sector)
            .collect();
        let mut entities: Vec<String> = group_bus.iter().map(|b| entity_code(*b)).collect();
        entities.sort();
        entities.dedup();
        let group = Group {
            data,
            versions: [r, c],
            bus: group_bus,
            totals: totals.get(&sector).cloned().unwrap_or_default(),
            monthly: monthly.get(&sector).cloned().unwrap_or_default(),
        };
        let mut kpis = Vec::new();
        let mut unavailable = Vec::new();
        for d in CATALOG.iter().filter(|d| d.sector == sector) {
            let missing: Vec<String> = drivers_of(d)
                .into_iter()
                .filter(|code| !group.has_driver(code))
                .map(str::to_owned)
                .collect();
            if !missing.is_empty() {
                unavailable.push((d.code.to_owned(), missing));
                continue;
            }
            let range = (q.from, q.to);
            let values = [
                group.value(d, 0, &group.totals[0], range),
                group.value(d, 1, &group.totals[1], range),
            ];
            let variance = match values {
                [Some(a), Some(b)] => Some(b.saturating_sub(a)),
                _ => None,
            };
            let mut spark_reference = Vec::new();
            let mut spark_compare = Vec::new();
            for m in &months {
                let lines = group.monthly.get(m).unwrap_or(&empty);
                spark_reference.push(group.value(d, 0, &lines[0], (*m, *m)));
                spark_compare.push(if last_compare.is_some_and(|last| *m > last) {
                    None
                } else {
                    group.value(d, 1, &lines[1], (*m, *m))
                });
            }
            kpis.push(KpiValue {
                code: d.code.to_owned(),
                unit: d.unit,
                per: match d.den {
                    Term::Driver(code) if d.unit == SectorKpiUnit::MoneyPerUnit => Some(code.to_owned()),
                    _ => None,
                },
                inputs: inputs_of(d),
                reference: values[0],
                compare: values[1],
                variance,
                variance_bps: match (d.unit, values[0], variance) {
                    (SectorKpiUnit::Percent, ..) => None,
                    (_, Some(a), Some(v)) => variance_bps(a, v),
                    _ => None,
                },
                better_up: d.better_up,
                favorable: variance.is_none_or(|v| v == 0 || (v > 0) == d.better_up),
                spark_reference,
                spark_compare,
            });
        }
        sections.push(KpiSection {
            sector,
            entities,
            kpis,
            unavailable,
        });
    }

    // Title: how many indicators beat the reference, and the one to watch
    // (largest unfavourable relative variance; percentages in points).
    let all: Vec<&KpiValue> = sections.iter().flat_map(|s| s.kpis.iter()).collect();
    let compared: Vec<&&KpiValue> = all.iter().filter(|k| k.variance.is_some()).collect();
    let better = compared
        .iter()
        .filter(|k| k.favorable && k.variance != Some(0))
        .count();
    let weight = |k: &KpiValue| -> i64 {
        match k.unit {
            SectorKpiUnit::Percent => k.variance.unwrap_or(0).saturating_abs(),
            _ => i64::from(k.variance_bps.unwrap_or(0)).saturating_abs(),
        }
    };
    let worst = compared.iter().filter(|k| !k.favorable).max_by_key(|k| weight(k));
    let headline = match worst {
        _ if compared.is_empty() => Headline::new("dashboard.kpis.headline.none"),
        Some(w) => Headline::new("dashboard.kpis.headline.watch")
            .count("better", better as i64)
            .count("total", compared.len() as i64)
            .version("reference", &req.reference)
            .kpi("kpi", &w.code),
        None => Headline::new("dashboard.kpis.headline.allBetter")
            .count("total", compared.len() as i64)
            .version("reference", &req.reference),
    };

    Ok(KpiReport {
        currency: range.currency.clone(),
        reference: req.reference.clone(),
        compare: req.compare.clone(),
        spark_periods: months.iter().map(|m| format_period(*m)).collect(),
        sections,
        headline,
        warnings: range.warnings,
        sources: collect(data, &q),
    })
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn divides_in_the_unit_of_the_indicator() {
        // 1 234,56 MAD over 3 students (300 hundredths) → 411,52 MAD each.
        assert_eq!(
            divide(
                SectorKpiUnit::MoneyPerUnit,
                Decimal::from(123_456),
                Decimal::from(300)
            ),
            Some(41_152)
        );
        assert_eq!(
            divide(SectorKpiUnit::Percent, Decimal::from(1), Decimal::from(3)),
            Some(3_333)
        );
        assert_eq!(
            divide(SectorKpiUnit::Quantity, Decimal::from(950), Decimal::from(200)),
            Some(475)
        );
        assert_eq!(
            divide(SectorKpiUnit::Percent, Decimal::from(5), Decimal::ZERO),
            None
        );
    }

    #[test]
    fn counts_calendar_days() {
        let p = |s: &str| parse_period(s).unwrap_or_default();
        assert_eq!(days_in_month(p("2027-02")), 28);
        assert_eq!(days_in_month(p("2028-02")), 29);
        assert_eq!(days_in_month(p("2026-09")), 30);
        assert_eq!(days_in_month(p("2026-12")), 31);
    }

    #[test]
    fn every_driver_of_the_catalog_exists_in_the_templates() {
        let known: Vec<String> = crate::project::settings::templates::drivers(None)
            .into_iter()
            .map(|d| d.code)
            .collect();
        for d in &CATALOG {
            for code in drivers_of(d) {
                assert!(known.iter().any(|k| k == code), "{code}");
            }
        }
    }
}
