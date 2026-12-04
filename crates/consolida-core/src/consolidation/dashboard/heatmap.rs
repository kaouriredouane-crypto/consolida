//! EX-D04: heat map of the variances, entities (or BUs) × management
//! families, each cell coloured by the materiality threshold that applies.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::super::analysis::variance_bps;
use super::super::dataset::Prepared;
use super::super::rows::Query;
use super::super::types::{Dim, EngineWarning};
use super::super::{consolidate, invalid};
use super::message::Headline;
use super::sources::{collect, SourceInfo};
use super::summary::is_system;
use super::DashboardRequest;
use crate::error::AppError;
use crate::project::settings::{is_significant, threshold_for, Threshold, FAMILIES};
use crate::security::permissions::Scope;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum HeatmapRows {
    Entity,
    Bu,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct HeatmapRequest {
    pub filters: DashboardRequest,
    pub rows: HeatmapRows,
}

/// Reading of a cell against its threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum HeatStatus {
    /// No amount in either version.
    Empty,
    /// Below the threshold.
    Neutral,
    Favorable,
    Unfavorable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct HeatmapCell {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reference: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub compare: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variance: i64,
    pub variance_bps: Option<i32>,
    pub status: HeatStatus,
    /// 0 below the threshold, 1 beyond it, 2 beyond twice the threshold.
    pub severity: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct HeatRow {
    /// Entity or BU code.
    pub code: String,
    /// Entity of a BU row (the entity itself for an entity row).
    pub entity: String,
    /// One cell per column, in the order of `columns`.
    pub cells: Vec<HeatmapCell>,
    /// Net result of the row.
    pub total: HeatmapCell,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct HeatmapReport {
    pub currency: String,
    pub reference: String,
    pub compare: String,
    pub rows_by: HeatmapRows,
    /// Families (and system lines) with figures, in presentation order.
    pub columns: Vec<String>,
    pub rows: Vec<HeatRow>,
    /// Column totals, then the grand total.
    pub totals: Vec<HeatmapCell>,
    pub total: HeatmapCell,
    /// Cells beyond their threshold.
    pub alerts: u32,
    pub headline: Headline,
    pub warnings: Vec<EngineWarning>,
    pub sources: SourceInfo,
}

/// Threshold of a whole family for an entity: the entity override, else
/// the default (account overrides do not apply to a family).
fn family_threshold<'a>(thresholds: &'a [Threshold], entity: &str) -> Option<&'a Threshold> {
    threshold_for(thresholds, entity, "\u{0}")
}

fn doubled(t: &Threshold) -> Threshold {
    Threshold {
        pct_bps: t.pct_bps.saturating_mul(2),
        abs_cents: t.abs_cents.saturating_mul(2),
        ..t.clone()
    }
}

fn cell(reference: i64, compare: i64, threshold: Option<&Threshold>) -> HeatmapCell {
    let variance = compare.saturating_sub(reference);
    let (status, severity) = if reference == 0 && compare == 0 {
        (HeatStatus::Empty, 0)
    } else {
        match threshold {
            Some(t) if variance != 0 && is_significant(t, compare, reference) => (
                if variance > 0 {
                    HeatStatus::Favorable
                } else {
                    HeatStatus::Unfavorable
                },
                if is_significant(&doubled(t), compare, reference) {
                    2
                } else {
                    1
                },
            ),
            _ => (HeatStatus::Neutral, 0),
        }
    };
    HeatmapCell {
        reference,
        compare,
        variance,
        variance_bps: variance_bps(reference, variance),
        status,
        severity,
    }
}

/// Heat map of the dashboard filters (EX-D04).
pub fn heatmap_report(
    data: &Prepared,
    req: &HeatmapRequest,
    scope: &Scope,
) -> Result<HeatmapReport, AppError> {
    let f = &req.filters;
    if f.reference == f.compare {
        return Err(invalid("consolidation.errors.versions", f.compare.clone()));
    }
    let versions = vec![f.reference.clone(), f.compare.clone()];
    let row_dim = match req.rows {
        HeatmapRows::Entity => Dim::Entity,
        HeatmapRows::Bu => Dim::Bu,
    };
    let cube = consolidate(
        data,
        &f.query(versions.clone(), vec![row_dim, Dim::Family, Dim::Account]),
        scope,
    )?;
    let mut sums: BTreeMap<(String, String), [i64; 2]> = BTreeMap::new();
    let mut lines: BTreeSet<String> = BTreeSet::new();
    for c in &cube.cells {
        // The engine keys a system line by its own code as family.
        let line = if is_system(&c.key[1]) {
            c.key[2].clone()
        } else {
            c.key[1].clone()
        };
        let e = sums.entry((c.key[0].clone(), line.clone())).or_default();
        for (i, x) in e.iter_mut().enumerate() {
            *x = x.saturating_add(c.values.get(i).copied().unwrap_or(0));
        }
        lines.insert(line);
    }
    let mut columns: Vec<String> = Vec::new();
    for family in FAMILIES {
        if lines.contains(family) {
            columns.push(family.to_string());
        }
        if let Some(s) = super::system_after(family) {
            if lines.contains(s) {
                columns.push(s.to_owned());
            }
        }
    }
    let entity_of = |code: &str| -> String {
        match req.rows {
            HeatmapRows::Entity => code.to_owned(),
            HeatmapRows::Bu => data
                .bu_ix
                .get(code)
                .and_then(|b| data.bu_entity.get(*b as usize))
                .and_then(|e| data.entities.get(*e as usize))
                .map(|e| e.code.clone())
                .unwrap_or_default(),
        }
    };
    let thresholds = &data.settings.thresholds;
    let row_codes: BTreeSet<&String> = sums.keys().map(|(r, _)| r).collect();
    let mut rows = Vec::new();
    let mut column_sums = vec![[0_i64; 2]; columns.len()];
    let mut grand = [0_i64; 2];
    let mut alerts: u32 = 0;
    let mut worst: Option<(String, String, i64)> = None;
    for code in row_codes {
        let entity = entity_of(code);
        let t = family_threshold(thresholds, &entity);
        let mut row_sum = [0_i64; 2];
        let mut cells = Vec::with_capacity(columns.len());
        for (i, line) in columns.iter().enumerate() {
            let s = sums
                .get(&(code.clone(), line.clone()))
                .copied()
                .unwrap_or_default();
            for k in 0..2 {
                row_sum[k] = row_sum[k].saturating_add(s[k]);
                column_sums[i][k] = column_sums[i][k].saturating_add(s[k]);
            }
            let c = cell(s[0], s[1], t);
            if c.severity > 0 {
                alerts = alerts.saturating_add(1);
                if c.status == HeatStatus::Unfavorable && worst.as_ref().is_none_or(|w| c.variance < w.2) {
                    worst = Some((code.clone(), line.clone(), c.variance));
                }
            }
            cells.push(c);
        }
        for k in 0..2 {
            grand[k] = grand[k].saturating_add(row_sum[k]);
        }
        rows.push(HeatRow {
            code: code.clone(),
            total: cell(row_sum[0], row_sum[1], t),
            entity,
            cells,
        });
    }
    let default = family_threshold(thresholds, "");
    let totals: Vec<HeatmapCell> = column_sums.iter().map(|s| cell(s[0], s[1], default)).collect();

    let headline = match worst {
        Some((code, line, variance)) => {
            let h = Headline::new(match req.rows {
                HeatmapRows::Entity => "dashboard.heatmap.headline.worstEntity",
                HeatmapRows::Bu => "dashboard.heatmap.headline.worstBu",
            })
            .count("count", i64::from(alerts))
            .line("line", &line)
            .money("variance", variance.saturating_abs());
            match req.rows {
                HeatmapRows::Entity => h.entity("row", &code),
                HeatmapRows::Bu => h.bu("row", &code),
            }
        }
        None if alerts > 0 => {
            Headline::new("dashboard.heatmap.headline.favorableOnly").count("count", i64::from(alerts))
        }
        None => Headline::new("dashboard.heatmap.headline.none"),
    };
    let q = Query::new(data, &f.query(versions, vec![]), scope)?;
    Ok(HeatmapReport {
        currency: cube.currency.clone(),
        reference: f.reference.clone(),
        compare: f.compare.clone(),
        rows_by: req.rows,
        columns,
        rows,
        totals,
        total: cell(grand[0], grand[1], default),
        alerts,
        headline,
        warnings: cube.warnings,
        sources: collect(data, &q),
    })
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    fn threshold(scope: &str, target: &str, pct_bps: i32, abs_cents: i64) -> Threshold {
        Threshold {
            scope: scope.into(),
            target: target.into(),
            pct_bps,
            abs_cents,
            logic: "AND".into(),
        }
    }

    #[test]
    fn cells_read_their_threshold_and_twice_it() {
        let t = threshold("DEFAULT", "", 500, 10_000);
        assert_eq!(cell(0, 0, Some(&t)).status, HeatStatus::Empty);
        let small = cell(1_000_000, 1_020_000, Some(&t));
        assert_eq!((small.status, small.severity), (HeatStatus::Neutral, 0));
        let over = cell(1_000_000, 1_060_000, Some(&t));
        assert_eq!((over.status, over.severity), (HeatStatus::Favorable, 1));
        let far = cell(-1_000_000, -1_150_000, Some(&t));
        assert_eq!((far.status, far.severity), (HeatStatus::Unfavorable, 2));
        assert_eq!(far.variance_bps, Some(-1_500));
        assert_eq!(cell(10, 99, None).status, HeatStatus::Neutral);
    }

    #[test]
    fn a_family_uses_the_entity_threshold_then_the_default() {
        let list = vec![
            threshold("ACCOUNT", "7111", 1, 1),
            threshold("ENTITY", "UA", 1_000, 0),
            threshold("DEFAULT", "", 500, 0),
        ];
        assert_eq!(family_threshold(&list, "UA").map(|t| t.pct_bps), Some(1_000));
        assert_eq!(family_threshold(&list, "HO").map(|t| t.pct_bps), Some(500));
    }
}
