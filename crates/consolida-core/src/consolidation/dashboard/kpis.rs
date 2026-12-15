//! EX-D07: the indicators of the KPI library (`kpi_library`, validated by
//! the owner on 05/12/2026) and the custom KPIs of the project (EX-K03),
//! each computed from its formula in the KPI language. Transversal
//! indicators are computed on the whole perimeter, sector indicators on the
//! entities of the perimeter that belong to that sector.

use serde::{Deserialize, Serialize};

use super::super::analysis::variance_bps;
use super::super::dataset::{format_period, Prepared};
use super::super::formula::{Selector, Slot};
use super::super::types::EngineWarning;
use super::kpi_context::{
    cards, drivers_of, entity_of, sector_of, target_for, target_status, value, Card, Ctx, KpiTargetStatus,
    Span,
};
use super::kpi_figures::{Chart, GroupFigures};
use super::kpi_library::{KpiDirection, SectorKpiUnit, ALL_SECTORS};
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
    /// A KPI created by the user (labels in the settings).
    pub custom: bool,
    /// Target of the section, prorated for an amount; position of the
    /// compared value against it.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub target: Option<i64>,
    pub target_status: Option<KpiTargetStatus>,
    pub tolerance_bps: Option<i32>,
    /// External benchmark and its source.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub benchmark: Option<i64>,
    pub benchmark_source: Option<String>,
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

/// Indicators of the KPI library and custom KPIs on the dashboard filters
/// (EX-D07).
pub fn kpi_report(data: &Prepared, req: &DashboardRequest, scope: &Scope) -> Result<KpiReport, AppError> {
    let ctx = Ctx::new(data, req, scope)?;
    let chart = Chart::new(data);
    let (fy_from, fy_to) = (ctx.fy_from, ctx.fy_to);

    // Last month of an actual compared version: no sparkline point after.
    let compare_is_actual = data
        .settings
        .versions
        .iter()
        .any(|v| v.code == req.compare && v.kind == "REALISE");
    let last_compare = ctx
        .book
        .iter()
        .filter(|(m, entries)| **m >= fy_from && **m <= fy_to && entries.iter().any(|e| e.cents[1] != 0))
        .map(|(m, _)| *m)
        .next_back()
        .filter(|_| compare_is_actual);
    let months: Vec<i32> = (fy_from..=fy_to).collect();
    let cards = cards(data);

    // Sections: transversal first, then each sector of the perimeter that
    // has cards.
    let mut sectors: Vec<String> = vec![ALL_SECTORS.to_owned()];
    for bu in &ctx.bus {
        let s = sector_of(data, *bu);
        if cards.iter().any(|k| k.sector == s) && !sectors.contains(&s) {
            sectors.push(s);
        }
    }
    let range = ctx.range();
    let mut sections = Vec::new();
    for sector in sectors {
        let group_bus = ctx.section_bus(data, &sector);
        let mut entities: Vec<String> = group_bus
            .iter()
            .filter_map(|b| entity_of(data, *b).map(|e| e.code.clone()))
            .collect();
        entities.sort();
        entities.dedup();
        let fig = GroupFigures::new(data, &chart, &ctx.book, &group_bus, ctx.versions, ctx.shifts);
        // A single entity: its own target first.
        let only = (entities.len() == 1).then(|| entities[0].as_str());
        let mut kpis = Vec::new();
        let mut unavailable = Vec::new();
        for card in cards.iter().filter(|k| k.sector == sector) {
            let missing: Vec<String> = drivers_of(&card.expr)
                .into_iter()
                .filter(|code| !fig.has_driver(code))
                .collect();
            if !missing.is_empty() {
                unavailable.push((card.code.clone(), missing));
                continue;
            }
            let spark = |slot: Slot, m: i32| {
                let span = Span {
                    from: m,
                    to: m,
                    fiscal_from: fy_from,
                };
                value(card.unit, &card.expr, &fig, slot, &span)
            };
            let values = [
                value(card.unit, &card.expr, &fig, Slot::Reference, &range),
                value(card.unit, &card.expr, &fig, Slot::Compare, &range),
            ];
            let spark_reference = months.iter().map(|m| spark(Slot::Reference, *m)).collect();
            let spark_compare = months
                .iter()
                .map(|m| {
                    if last_compare.is_some_and(|last| *m > last) {
                        None
                    } else {
                        spark(Slot::Compare, *m)
                    }
                })
                .collect();
            kpis.push(kpi_value(
                &ctx,
                data,
                card,
                values,
                only,
                spark_reference,
                spark_compare,
            ));
        }
        sections.push(KpiSection {
            sector,
            entities,
            kpis,
            unavailable,
        });
    }

    Ok(KpiReport {
        currency: ctx.cube.currency.clone(),
        reference: req.reference.clone(),
        compare: req.compare.clone(),
        spark_periods: months.iter().map(|m| format_period(*m)).collect(),
        headline: headline(&sections, req),
        sections,
        warnings: ctx.cube.warnings.clone(),
        sources: collect(data, &ctx.q),
    })
}

fn kpi_value(
    ctx: &Ctx,
    data: &Prepared,
    card: &Card,
    values: [Option<i64>; 2],
    entity: Option<&str>,
    spark_reference: Vec<Option<i64>>,
    spark_compare: Vec<Option<i64>>,
) -> KpiValue {
    let variance = match values {
        [Some(a), Some(b)] => Some(b.saturating_sub(a)),
        _ => None,
    };
    let target = target_for(data, &card.code, entity);
    let goal = target.and_then(|t| t.target).map(|t| ctx.prorated(card.unit, t));
    let tolerance = target.map_or(0, |t| t.tolerance_bps);
    KpiValue {
        code: card.code.clone(),
        unit: card.unit,
        per: card.per.clone(),
        formula: card.formula.clone(),
        inputs: card.expr.selectors().iter().map(Selector::input).collect(),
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
        custom: card.custom,
        target: goal,
        target_status: target_status(card.direction, values[1], goal, tolerance),
        tolerance_bps: (goal.is_some() && card.direction == KpiDirection::Target).then_some(tolerance),
        benchmark: target.and_then(|t| t.benchmark),
        benchmark_source: target
            .filter(|t| t.benchmark.is_some() && !t.benchmark_source.is_empty())
            .map(|t| t.benchmark_source.clone()),
        spark_reference,
        spark_compare,
    }
}

/// Title: how many indicators beat the reference, and the one to watch
/// (largest unfavourable relative variance; percentages in points).
/// Indicators read against a target are not counted.
fn headline(sections: &[KpiSection], req: &DashboardRequest) -> Headline {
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
    match worst {
        _ if compared.is_empty() => Headline::new("dashboard.kpis.headline.none"),
        Some(w) => Headline::new("dashboard.kpis.headline.watch")
            .count("better", better as i64)
            .count("total", compared.len() as i64)
            .version("reference", &req.reference)
            .kpi("kpi", &w.code),
        None => Headline::new("dashboard.kpis.headline.allBetter")
            .count("total", compared.len() as i64)
            .version("reference", &req.reference),
    }
}
