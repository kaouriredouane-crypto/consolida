//! Detail of a KPI by entity and by BU (the KPI card; reading of the
//! programme margin per BU), and preview of a formula being written in the
//! KPI editor (PRD EX-K03).

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use super::super::dataset::Prepared;
use super::super::formula::{check, parse, FormulaError, Slot};
use super::super::invalid;
use super::kpi_context::{
    cards, drivers_of, entity_of, target_for, target_status, value, Card, Ctx, KpiTargetStatus,
};
use super::kpi_figures::{Chart, GroupFigures};
use super::kpi_library::{SectorKpiUnit, ALL_SECTORS};
use super::DashboardRequest;
use crate::error::AppError;
use crate::project::settings::formula_known;
use crate::security::permissions::Scope;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiDetailRequest {
    pub filters: DashboardRequest,
    pub code: String,
}

/// The KPI on one entity, or on one BU of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiDetailRow {
    /// `true`: a BU of the entity above.
    pub is_bu: bool,
    pub code: String,
    pub entity: String,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub reference: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub compare: Option<i64>,
    /// Target of the entity (entity rows only), prorated for an amount.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub target: Option<i64>,
    pub target_status: Option<KpiTargetStatus>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub benchmark: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiDetail {
    pub code: String,
    pub unit: SectorKpiUnit,
    pub reference: String,
    pub compare: String,
    /// Each entity of the section, followed by its BUs.
    pub rows: Vec<KpiDetailRow>,
}

fn values(card: &Card, fig: &GroupFigures, ctx: &Ctx) -> [Option<i64>; 2] {
    if drivers_of(&card.expr).iter().any(|d| !fig.has_driver(d)) {
        return [None, None];
    }
    let range = ctx.range();
    [
        value(card.unit, &card.expr, fig, Slot::Reference, &range),
        value(card.unit, &card.expr, fig, Slot::Compare, &range),
    ]
}

/// A KPI of the library or a custom KPI, by entity and BU of its section.
pub fn kpi_detail(data: &Prepared, req: &KpiDetailRequest, scope: &Scope) -> Result<KpiDetail, AppError> {
    let card = cards(data)
        .into_iter()
        .find(|k| k.code == req.code)
        .ok_or_else(|| invalid("validation.kpiUnknown", req.code.clone()))?;
    let ctx = Ctx::new(data, &req.filters, scope)?;
    let chart = Chart::new(data);
    let mut by_entity: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for bu in ctx.section_bus(data, &card.sector) {
        if let Some(e) = entity_of(data, bu) {
            by_entity.entry(e.code.clone()).or_default().push(bu);
        }
    }
    let mut rows = Vec::new();
    for (entity, mut bus) in by_entity {
        let set: HashSet<u32> = bus.iter().copied().collect();
        let fig = GroupFigures::new(data, &chart, &ctx.book, &set, ctx.versions, ctx.shifts);
        let v = values(&card, &fig, &ctx);
        let target = target_for(data, &card.code, Some(&entity));
        let goal = target.and_then(|t| t.target).map(|t| ctx.prorated(card.unit, t));
        rows.push(KpiDetailRow {
            is_bu: false,
            code: entity.clone(),
            entity: entity.clone(),
            reference: v[0],
            compare: v[1],
            target: goal,
            target_status: target_status(card.direction, v[1], goal, target.map_or(0, |t| t.tolerance_bps)),
            benchmark: target.and_then(|t| t.benchmark),
        });
        bus.sort_by_key(|b| data.bus.get(*b as usize).map(|u| u.code.clone()));
        for bu in bus {
            let one: HashSet<u32> = [bu].into_iter().collect();
            let fig = GroupFigures::new(data, &chart, &ctx.book, &one, ctx.versions, ctx.shifts);
            let v = values(&card, &fig, &ctx);
            rows.push(KpiDetailRow {
                is_bu: true,
                code: data
                    .bus
                    .get(bu as usize)
                    .map(|u| u.code.clone())
                    .unwrap_or_default(),
                entity: entity.clone(),
                reference: v[0],
                compare: v[1],
                target: None,
                target_status: None,
                benchmark: None,
            });
        }
    }
    Ok(KpiDetail {
        code: card.code,
        unit: card.unit,
        reference: req.filters.reference.clone(),
        compare: req.filters.compare.clone(),
        rows,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiPreviewRequest {
    pub filters: DashboardRequest,
    pub formula: String,
    pub unit: SectorKpiUnit,
    /// `ALL` or a sector: the entities the KPI is computed on.
    pub sector: String,
}

/// Check of a formula and its value on the dashboard filters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiPreview {
    /// First problem of the formula, if any (nothing is computed then).
    pub error: Option<FormulaError>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub reference: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub compare: Option<i64>,
    /// Drivers read by the formula with no data on these entities.
    pub missing_drivers: Vec<String>,
    /// Number of entities of the perimeter in the sector.
    pub entities: u32,
}

pub fn kpi_preview(data: &Prepared, req: &KpiPreviewRequest, scope: &Scope) -> Result<KpiPreview, AppError> {
    let checked = parse(&req.formula).and_then(|e| check(&e, &formula_known(&data.settings)).map(|()| e));
    let expr = match checked {
        Ok(e) => e,
        Err(error) => {
            return Ok(KpiPreview {
                error: Some(error),
                reference: None,
                compare: None,
                missing_drivers: vec![],
                entities: 0,
            })
        }
    };
    let ctx = Ctx::new(data, &req.filters, scope)?;
    let chart = Chart::new(data);
    let sector = if req.sector.is_empty() {
        ALL_SECTORS
    } else {
        req.sector.as_str()
    };
    let bus = ctx.section_bus(data, sector);
    let entities: HashSet<u32> = bus
        .iter()
        .filter_map(|b| data.bu_entity.get(*b as usize).copied())
        .collect();
    let fig = GroupFigures::new(data, &chart, &ctx.book, &bus, ctx.versions, ctx.shifts);
    let missing_drivers: Vec<String> = drivers_of(&expr)
        .into_iter()
        .filter(|d| !fig.has_driver(d))
        .collect();
    let range = ctx.range();
    Ok(KpiPreview {
        error: None,
        reference: value(req.unit, &expr, &fig, Slot::Reference, &range),
        compare: value(req.unit, &expr, &fig, Slot::Compare, &range),
        missing_drivers,
        entities: u32::try_from(entities.len()).unwrap_or(u32::MAX),
    })
}
