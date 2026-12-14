//! EX-D06: values of a transverse axis compared (revenue, margin, coverage,
//! sector indicator). A margin is computed only on the BUs that have
//! income and charges (CLAUDE.md §6.6); the coverage goes with it.

use std::collections::BTreeMap;

use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use super::super::allocate::driver_weight;
use super::super::analysis::variance_bps;
use super::super::dataset::Prepared;
use super::super::rows::Query;
use super::super::types::{Dim, EngineWarning, MarginCoverage};
use super::super::{consolidate, invalid};
use super::message::Headline;
use super::sources::{collect, SourceInfo};
use super::summary::ratio_bps;
use super::DashboardRequest;
use crate::error::AppError;
use crate::security::permissions::Scope;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AxisRequest {
    pub filters: DashboardRequest,
    /// Axis code; the first axis of the settings when `None`.
    pub axis: Option<String>,
}

/// Figures of one version for one axis value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AxisFigures {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub revenue: i64,
    /// Result of every BU of the value.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub result: i64,
    /// Result of the BUs with income and charges only.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub margin: Option<i64>,
    /// Margin / revenue of the same BUs, in basis points.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub margin_bps: Option<i64>,
    /// Sector indicator: amount per driver unit, in cents.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub per_unit: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AxisRow {
    /// Value code; `""` for the BUs without a value.
    pub value: String,
    pub label: String,
    pub bus: Vec<String>,
    pub reference: AxisFigures,
    pub compare: AxisFigures,
    /// Result variance (compare − reference).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variance: i64,
    pub variance_bps: Option<i32>,
    pub favorable: bool,
    /// Coverage of the compared version (EX-C20).
    pub complete: Vec<String>,
    pub charges_only: Vec<String>,
    pub revenue_only: Vec<String>,
    pub partial: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AxisReport {
    pub currency: String,
    pub reference: String,
    pub compare: String,
    /// Axis shown; `None` when the settings have no axis.
    pub axis: Option<String>,
    pub axis_name: Option<String>,
    /// Every axis of the settings: (code, name).
    pub axes: Vec<(String, String)>,
    /// Account and driver of the sector indicator.
    pub per_unit_account: Option<String>,
    pub per_unit_driver: Option<String>,
    /// Sorted by compared revenue, the largest first.
    pub rows: Vec<AxisRow>,
    pub headline: Headline,
    pub warnings: Vec<EngineWarning>,
    pub sources: SourceInfo,
}

fn round(x: Decimal) -> Option<i64> {
    i64::try_from(x.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)).ok()
}

/// Value code, label, and the BUs of the perimeter (index, code).
type Group = (String, String, Vec<(usize, String)>);

/// Per BU and version: revenue, result, sector account amount.
#[derive(Default, Clone, Copy)]
struct BuSums {
    revenue: [i64; 2],
    result: [i64; 2],
    account: [i64; 2],
}

/// Values of a transverse axis (EX-D06).
pub fn axis_report(data: &Prepared, req: &AxisRequest, scope: &Scope) -> Result<AxisReport, AppError> {
    let f = &req.filters;
    if f.reference == f.compare {
        return Err(invalid("consolidation.errors.versions", f.compare.clone()));
    }
    let versions = vec![f.reference.clone(), f.compare.clone()];
    let q = Query::new(data, &f.query(versions.clone(), vec![]), scope)?;
    let axes: Vec<(String, String)> = data
        .settings
        .axes
        .iter()
        .map(|a| (a.code.clone(), a.name.clone()))
        .collect();
    let axis = match &req.axis {
        Some(code) => Some(
            data.settings
                .axes
                .iter()
                .find(|a| &a.code == code)
                .ok_or_else(|| invalid("consolidation.errors.axis", code.clone()))?,
        ),
        None => data.settings.axes.first(),
    };
    let Some(axis) = axis else {
        return Ok(AxisReport {
            currency: data.currency.clone(),
            reference: f.reference.clone(),
            compare: f.compare.clone(),
            axis: None,
            axis_name: None,
            axes,
            per_unit_account: None,
            per_unit_driver: None,
            rows: Vec::new(),
            headline: Headline::new("dashboard.axes.headline.noAxis"),
            warnings: Vec::new(),
            sources: collect(data, &q),
        });
    };

    // Sector indicator: the first account of the chart linked to a driver.
    let linked = data
        .settings
        .accounts
        .iter()
        .find_map(|a| Some((a.code.clone(), a.driver.clone()?, a.nature == "PRODUIT")));
    let cube = consolidate(
        data,
        &f.query(versions, vec![Dim::Bu, Dim::Family, Dim::Account]),
        scope,
    )?;
    let mut by_bu: BTreeMap<String, BuSums> = BTreeMap::new();
    for c in &cube.cells {
        let s = by_bu.entry(c.key[0].clone()).or_default();
        for i in 0..2 {
            let v = c.values.get(i).copied().unwrap_or(0);
            s.result[i] = s.result[i].saturating_add(v);
            if c.key[1] == "REVENUE" {
                s.revenue[i] = s.revenue[i].saturating_add(v);
            }
            if linked.as_ref().is_some_and(|(a, ..)| *a == c.key[2]) {
                s.account[i] = s.account[i].saturating_add(v);
            }
        }
    }
    let coverage = |code: &str| -> MarginCoverage {
        cube.coverage
            .iter()
            .find(|c| c.version == code)
            .cloned()
            .unwrap_or_default()
    };
    let cov = [coverage(&f.reference), coverage(&f.compare)];

    // BUs of the perimeter, grouped by value (in the order of the axis).
    let mut groups: Vec<Group> = axis
        .values
        .iter()
        .map(|v| (v.code.clone(), v.label.clone(), Vec::new()))
        .collect();
    groups.push((String::new(), String::new(), Vec::new()));
    for (i, b) in data.bus.iter().enumerate() {
        if !q.bu_in.get(i).copied().unwrap_or(false) {
            continue;
        }
        let value = axis.assignments.get(&b.code).cloned().unwrap_or_default();
        if let Some(g) = groups.iter_mut().find(|g| g.0 == value) {
            g.2.push((i, b.code.clone()));
        }
    }
    let driver = linked
        .as_ref()
        .and_then(|(_, d, _)| data.driver_ix.get(d).copied());
    let sign = if linked.as_ref().is_some_and(|l| l.2) {
        1
    } else {
        -1
    };

    let mut rows = Vec::new();
    for (value, label, bus) in groups {
        if bus.is_empty() {
            continue;
        }
        let figures = |v: usize| -> AxisFigures {
            let complete = &cov[v].complete;
            let mut x = AxisFigures::default();
            let (mut margin, mut base, mut any) = (0_i64, 0_i64, false);
            let mut amount = 0_i64;
            let mut qty = Decimal::ZERO;
            for (ix, code) in &bus {
                let s = by_bu.get(code).copied().unwrap_or_default();
                x.revenue = x.revenue.saturating_add(s.revenue[v]);
                x.result = x.result.saturating_add(s.result[v]);
                if complete.contains(code) {
                    any = true;
                    margin = margin.saturating_add(s.result[v]);
                    base = base.saturating_add(s.revenue[v]);
                }
                amount = amount.saturating_add(s.account[v]);
                if let (Some(d), Some(&version)) = (driver, q.versions.get(v)) {
                    let bu = u32::try_from(*ix).unwrap_or(u32::MAX);
                    qty += driver_weight(data, version, bu, d, q.window(version, (q.from, q.to)));
                }
            }
            if any {
                x.margin = Some(margin);
                x.margin_bps = ratio_bps(margin, base);
            }
            if !qty.is_zero() {
                x.per_unit = Decimal::from(amount.saturating_mul(sign))
                    .checked_mul(Decimal::from(100))
                    .map(|n| n / qty)
                    .and_then(round);
            }
            x
        };
        let (reference, compare) = (figures(0), figures(1));
        let variance = compare.result.saturating_sub(reference.result);
        let in_value = |list: &[String]| -> Vec<String> {
            bus.iter()
                .filter(|(_, c)| list.contains(c))
                .map(|(_, c)| c.clone())
                .collect()
        };
        let (complete, charges_only, revenue_only) = (
            in_value(&cov[1].complete),
            in_value(&cov[1].charges_only),
            in_value(&cov[1].revenue_only),
        );
        rows.push(AxisRow {
            label,
            bus: bus.into_iter().map(|(_, c)| c).collect(),
            variance,
            variance_bps: variance_bps(reference.result, variance),
            favorable: variance >= 0,
            partial: !charges_only.is_empty() || !revenue_only.is_empty(),
            complete,
            charges_only,
            revenue_only,
            reference,
            compare,
            value,
        });
    }
    rows.sort_by(|a, b| {
        b.compare
            .revenue
            .cmp(&a.compare.revenue)
            .then(a.value.cmp(&b.value))
    });

    let with_margin: Vec<(&AxisRow, i64)> = rows
        .iter()
        .filter(|r| !r.value.is_empty())
        .filter_map(|r| Some((r, r.compare.margin_bps?)))
        .collect();
    let best = with_margin.iter().max_by_key(|(_, m)| *m);
    let worst = with_margin.iter().min_by_key(|(_, m)| *m);
    let pct = |m: i64| i32::try_from(m).unwrap_or(0);
    let headline = match (best, worst) {
        (Some((b, bm)), Some((w, wm))) if b.value != w.value => {
            Headline::new("dashboard.axes.headline.spread")
                .text("best", &b.label)
                .bps("bestPct", pct(*bm))
                .text("worst", &w.label)
                .bps("worstPct", pct(*wm))
        }
        (Some((b, bm)), _) => Headline::new("dashboard.axes.headline.single")
            .text("value", &b.label)
            .bps("pct", pct(*bm)),
        _ => Headline::new("dashboard.axes.headline.noMargin"),
    };
    Ok(AxisReport {
        currency: cube.currency.clone(),
        reference: f.reference.clone(),
        compare: f.compare.clone(),
        axis: Some(axis.code.clone()),
        axis_name: Some(axis.name.clone()),
        axes,
        per_unit_account: linked.as_ref().map(|l| l.0.clone()),
        per_unit_driver: linked.map(|l| l.1),
        rows,
        headline,
        warnings: cube.warnings,
        sources: collect(data, &q),
    })
}
