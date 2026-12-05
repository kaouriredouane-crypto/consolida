//! EX-D07: the indicators of the KPI library (`kpi_library`, validated by
//! the owner on 05/12/2026), each computed from its formula in the KPI
//! language (`consolidation::formula`). Transversal indicators are computed
//! on the whole perimeter, sector indicators on the entities of the
//! perimeter that belong to that sector.

use std::collections::{BTreeMap, HashSet};

use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use super::super::analysis::variance_bps;
use super::super::dataset::{format_period, parse_period, Prepared};
use super::super::formula::{evaluate, parse, Expr, Figures, Frame, Selector, Slot};
use super::super::rows::Query;
use super::super::types::{Dim, EngineWarning};
use super::super::{consolidate, invalid};
use super::kpi_figures::{Book, Chart, Entry, GroupFigures};
use super::kpi_library::{KpiDirection, LibraryKpi, SectorKpiUnit, ALL_SECTORS, LIBRARY};
use super::message::Headline;
use super::sources::{collect, SourceInfo};
use super::DashboardRequest;
use crate::error::AppError;
use crate::security::permissions::Scope;

/// One indicator, computed for the reference and the compared version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiValue {
    pub code: String,
    pub unit: SectorKpiUnit,
    /// Unit of a per-unit amount or of a quantity (i18n `kpiPer.<CODE>`).
    pub per: Option<String>,
    /// Formula of the card, in the KPI language.
    pub formula: String,
    /// What the formula reads (`F:`, `A:`, `G:`, `S:`, `D:` + code).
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
    pub direction: KpiDirection,
    /// No variance, or a variance in the favourable direction (always for
    /// an indicator read against a target).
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

fn round(x: Decimal) -> Option<i64> {
    i64::try_from(x.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)).ok()
}

/// A formula value in the unit of the indicator: basis points, cents (per
/// unit) or hundredths of a unit.
fn scaled(unit: SectorKpiUnit, x: Decimal) -> Option<i64> {
    let scale = match unit {
        SectorKpiUnit::Percent => 10_000,
        SectorKpiUnit::Money | SectorKpiUnit::MoneyPerUnit | SectorKpiUnit::Quantity => 100,
    };
    round(x.checked_mul(Decimal::from(scale))?)
}

fn drivers_of(expr: &Expr) -> Vec<String> {
    expr.selectors()
        .into_iter()
        .filter_map(|s| match s {
            Selector::Driver(code) => Some(code),
            _ => None,
        })
        .collect()
}

/// Months of the evaluation, and the version slots that are read.
struct Span {
    from: i32,
    to: i32,
    fiscal_from: i32,
}

fn value(card: &LibraryKpi, expr: &Expr, fig: &dyn Figures, slot: Slot, span: &Span) -> Option<i64> {
    let frame = Frame {
        slot,
        from: span.from,
        to: span.to,
        fiscal_from: span.fiscal_from,
    };
    scaled(card.unit, evaluate(expr, fig, &frame)?)
}

/// Statement amounts by BU, family, account and month, for the reference
/// and the compared version over `months`, and for the previous year
/// twelve months earlier.
fn book(
    data: &Prepared,
    req: &DashboardRequest,
    scope: &Scope,
    months: (i32, i32),
) -> Result<(Book, super::super::types::ResultCube), AppError> {
    let dims = vec![Dim::Bu, Dim::Family, Dim::Account, Dim::Period];
    let mut q = req.query(vec![req.reference.clone(), req.compare.clone()], dims.clone());
    q.from = format_period(months.0);
    q.to = format_period(months.1);
    let main = consolidate(data, &q, scope)?;
    let mut out: Book = BTreeMap::new();
    let mut push = |key: &[String], slot: usize, values: &[i64]| {
        let at = |i: usize| key.get(i).cloned().unwrap_or_default();
        let (Some(&bu), Some(m)) = (data.bu_ix.get(&at(0)), parse_period(&at(3))) else {
            return;
        };
        let mut cents = [0i64; 3];
        for (i, v) in values.iter().enumerate() {
            if let Some(c) = cents.get_mut(slot + i) {
                *c = *v;
            }
        }
        out.entry(m).or_default().push(Entry {
            bu,
            family: at(1),
            account: at(2),
            cents,
        });
    };
    for c in &main.cells {
        push(&c.key, 0, &c.values[..c.values.len().min(2)]);
    }
    if let Some(prior) = &req.prior {
        let mut pq = req.query(vec![prior.clone()], dims);
        pq.from = format_period(months.0 - 12);
        pq.to = format_period(months.1 - 12);
        for c in consolidate(data, &pq, scope)?.cells {
            push(&c.key, 2, &c.values[..c.values.len().min(1)]);
        }
    }
    Ok((out, main))
}

/// Indicators of the KPI library on the dashboard filters (EX-D07).
pub fn kpi_report(data: &Prepared, req: &DashboardRequest, scope: &Scope) -> Result<KpiReport, AppError> {
    if req.reference == req.compare {
        return Err(invalid("consolidation.errors.versions", req.compare.clone()));
    }
    let mut versions = vec![req.reference.clone(), req.compare.clone()];
    versions.extend(req.prior.clone());
    let q = Query::new(data, &req.query(versions, vec![]), scope)?;
    let (Some(&r), Some(&c)) = (q.versions.first(), q.versions.get(1)) else {
        return Err(invalid("consolidation.errors.versions", req.compare.clone()));
    };
    let prior = q.versions.get(2).copied();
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

    // Statement amounts over the analysed months and the fiscal year (the
    // sparklines, `YTD`).
    let (book, range) = book(data, req, scope, (q.from.min(fy_from), q.to.max(fy_to)))?;
    let chart = Chart::new(data);
    let entity_of = |bu: u32| {
        data.bu_entity
            .get(bu as usize)
            .and_then(|e| data.entities.get(*e as usize))
    };
    let sector_of = |bu: u32| entity_of(bu).map(|e| e.sector.clone()).unwrap_or_default();
    let bus: Vec<u32> = q
        .bu_in
        .iter()
        .enumerate()
        .filter(|(_, inside)| **inside)
        .filter_map(|(i, _)| u32::try_from(i).ok())
        .collect();

    // Last month of an actual compared version: no sparkline point after.
    let compare_is_actual = data
        .settings
        .versions
        .iter()
        .any(|v| v.code == req.compare && v.kind == "REALISE");
    let last_compare = book
        .iter()
        .filter(|(m, entries)| **m >= fy_from && **m <= fy_to && entries.iter().any(|e| e.cents[1] != 0))
        .map(|(m, _)| *m)
        .next_back()
        .filter(|_| compare_is_actual);
    let months: Vec<i32> = (fy_from..=fy_to).collect();
    let cards: Vec<(&LibraryKpi, Expr)> = LIBRARY
        .iter()
        .filter_map(|k| parse(k.formula).ok().map(|e| (k, e)))
        .collect();

    // Sections: transversal first, then each sector of the perimeter that
    // has cards in the library.
    let mut sectors: Vec<String> = vec![ALL_SECTORS.to_owned()];
    for bu in &bus {
        let s = sector_of(*bu);
        if LIBRARY.iter().any(|k| k.sector == s) && !sectors.contains(&s) {
            sectors.push(s);
        }
    }
    let range_span = Span {
        from: q.from,
        to: q.to,
        fiscal_from: fy_from,
    };
    let mut sections = Vec::new();
    for sector in sectors {
        let group_bus: HashSet<u32> = bus
            .iter()
            .copied()
            .filter(|b| sector == ALL_SECTORS || sector_of(*b) == sector)
            .collect();
        let mut entities: Vec<String> = group_bus
            .iter()
            .filter_map(|b| entity_of(*b).map(|e| e.code.clone()))
            .collect();
        entities.sort();
        entities.dedup();
        let fig = GroupFigures::new(data, &chart, &book, &group_bus, [Some(r), Some(c), prior]);
        let mut kpis = Vec::new();
        let mut unavailable = Vec::new();
        for (card, expr) in cards.iter().filter(|(k, _)| k.sector == sector) {
            let missing: Vec<String> = drivers_of(expr)
                .into_iter()
                .filter(|code| !fig.has_driver(code))
                .collect();
            if !missing.is_empty() {
                unavailable.push((card.code.to_owned(), missing));
                continue;
            }
            let values = [
                value(card, expr, &fig, Slot::Reference, &range_span),
                value(card, expr, &fig, Slot::Compare, &range_span),
            ];
            let variance = match values {
                [Some(a), Some(b)] => Some(b.saturating_sub(a)),
                _ => None,
            };
            let mut spark_reference = Vec::new();
            let mut spark_compare = Vec::new();
            for m in &months {
                let span = Span {
                    from: *m,
                    to: *m,
                    fiscal_from: fy_from,
                };
                spark_reference.push(value(card, expr, &fig, Slot::Reference, &span));
                spark_compare.push(if last_compare.is_some_and(|last| *m > last) {
                    None
                } else {
                    value(card, expr, &fig, Slot::Compare, &span)
                });
            }
            kpis.push(KpiValue {
                code: card.code.to_owned(),
                unit: card.unit,
                per: card.per.map(str::to_owned),
                formula: card.formula.to_owned(),
                inputs: expr.selectors().iter().map(Selector::input).collect(),
                reference: values[0],
                compare: values[1],
                variance,
                variance_bps: match (card.unit, values[0], variance) {
                    (SectorKpiUnit::Percent, ..) => None,
                    (_, Some(a), Some(v)) => variance_bps(a, v),
                    _ => None,
                },
                direction: card.direction,
                favorable: match card.direction {
                    KpiDirection::Target => true,
                    KpiDirection::Up => variance.is_none_or(|v| v >= 0),
                    KpiDirection::Down => variance.is_none_or(|v| v <= 0),
                },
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
    // Indicators read against a target are not counted.
    let all: Vec<&KpiValue> = sections.iter().flat_map(|s| s.kpis.iter()).collect();
    let compared: Vec<&&KpiValue> = all
        .iter()
        .filter(|k| k.variance.is_some() && k.direction != KpiDirection::Target)
        .collect();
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
    fn scales_in_the_unit_of_the_indicator() {
        let d = |s: &str| s.parse::<Decimal>().unwrap_or_default();
        // 411,52 MAD per student → cents.
        assert_eq!(scaled(SectorKpiUnit::MoneyPerUnit, d("411.52")), Some(41_152));
        assert_eq!(scaled(SectorKpiUnit::Percent, d("0.33333")), Some(3_333));
        assert_eq!(scaled(SectorKpiUnit::Quantity, d("4.75")), Some(475));
        assert_eq!(scaled(SectorKpiUnit::Money, d("-12.345")), Some(-1_235));
    }

    #[test]
    fn every_driver_of_the_library_exists_in_the_templates() {
        let known: Vec<String> = crate::project::settings::templates::drivers(None)
            .into_iter()
            .map(|d| d.code)
            .collect();
        for k in &LIBRARY {
            let expr = parse(k.formula).unwrap_or_else(|e| panic!("{}: {e:?}", k.code));
            for code in drivers_of(&expr) {
                assert!(known.contains(&code), "{}: {code}", k.code);
            }
        }
    }
}
