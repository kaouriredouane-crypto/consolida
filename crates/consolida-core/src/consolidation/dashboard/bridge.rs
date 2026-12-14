//! EX-D03: variance cascade from the reference to the compared version (or
//! to the landing), by line, by entity, and by volume, mix and price
//! effects when accounts are linked to an activity driver.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::super::analysis::{variance_bps, variance_report, VarianceRequest};
use super::super::dataset::{format_period, parse_period, Prepared};
use super::super::rows::Query;
use super::super::types::{Dim, EngineWarning};
use super::super::{consolidate, invalid};
use super::message::Headline;
use super::sources::{collect, SourceInfo};
use super::summary::{is_system, waterfall, BridgeStep, BridgeStepKind};
use super::DashboardRequest;
use crate::error::AppError;
use crate::security::permissions::Scope;

/// What the cascade ends on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum BridgeTarget {
    /// The compared version over the analysed months.
    Compare,
    /// Full-year landing: actual to date, then the remaining reference
    /// months (method « budget restant »), against the full-year reference.
    Landing,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BridgeRequest {
    pub filters: DashboardRequest,
    pub target: BridgeTarget,
}

/// Volume, mix and price effects of one account linked to a driver.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BridgeVpm {
    pub family: String,
    pub account: String,
    pub driver: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub qty_reference: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub qty_compare: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reference: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub compare: i64,
    /// `compare − reference` (positive = favourable under the sign convention).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variance: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub volume: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub mix: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub price: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BridgeReport {
    pub currency: String,
    pub reference: String,
    pub compare: String,
    pub target: BridgeTarget,
    /// Months of the reference figures.
    pub reference_from: String,
    pub reference_to: String,
    /// Months of the compared figures (the actuals of a landing).
    pub compare_from: String,
    pub compare_to: String,
    /// Last month of actuals used by a landing.
    pub last_actual: Option<String>,
    pub headline: Headline,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub start: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub end: i64,
    pub by_line: Vec<BridgeStep>,
    pub by_entity: Vec<BridgeStep>,
    /// `REFERENCE`, `VOLUME`, `MIX`, `PRICE`, `OTHER_LINES`, `COMPARE`;
    /// empty when no account linked to a driver has figures.
    pub by_effect: Vec<BridgeStep>,
    pub vpm: Vec<BridgeVpm>,
    pub warnings: Vec<EngineWarning>,
    pub sources: SourceInfo,
}

/// (family, account, entity) → [reference, compare].
type Leaves = BTreeMap<(String, String, String), [i64; 2]>;

fn add(leaves: &mut Leaves, key: (String, String, String), i: usize, cents: i64) {
    let e = leaves.entry(key).or_default();
    e[i] = e[i].saturating_add(cents);
}

/// Steps of the volume, mix and price effects; « other lines » holds the
/// variance of the accounts without a driver, so that the steps add up.
fn effect_steps(start: i64, end: i64, vpm: &[BridgeVpm]) -> Vec<BridgeStep> {
    if vpm.is_empty() {
        return Vec::new();
    }
    let sum = |f: fn(&BridgeVpm) -> i64| vpm.iter().map(f).fold(0_i64, i64::saturating_add);
    let (volume, mix, price) = (sum(|v| v.volume), sum(|v| v.mix), sum(|v| v.price));
    let other = end
        .saturating_sub(start)
        .saturating_sub(volume)
        .saturating_sub(mix)
        .saturating_sub(price);
    let step = |code: &str, kind, amount| BridgeStep {
        code: code.to_owned(),
        kind,
        amount,
    };
    vec![
        step("REFERENCE", BridgeStepKind::Start, start),
        step("VOLUME", BridgeStepKind::Delta, volume),
        step("MIX", BridgeStepKind::Delta, mix),
        step("PRICE", BridgeStepKind::Delta, price),
        step("OTHER_LINES", BridgeStepKind::Delta, other),
        step("COMPARE", BridgeStepKind::End, end),
    ]
}

/// Variance cascade of the dashboard filters (EX-D03).
pub fn bridge_report(data: &Prepared, req: &BridgeRequest, scope: &Scope) -> Result<BridgeReport, AppError> {
    let f = &req.filters;
    if f.reference == f.compare {
        return Err(invalid("consolidation.errors.versions", f.compare.clone()));
    }
    let versions = vec![f.reference.clone(), f.compare.clone()];
    let mut leaves: Leaves = BTreeMap::new();
    let (reference_range, compare_range, last_actual, cube) = match req.target {
        BridgeTarget::Compare => {
            let cube = consolidate(
                data,
                &f.query(versions.clone(), vec![Dim::Family, Dim::Account, Dim::Entity]),
                scope,
            )?;
            for c in &cube.cells {
                let key = (c.key[0].clone(), c.key[1].clone(), c.key[2].clone());
                for i in 0..2 {
                    add(&mut leaves, key.clone(), i, c.values.get(i).copied().unwrap_or(0));
                }
            }
            let range = (f.from.clone(), f.to.clone());
            (range.clone(), range, None, cube)
        }
        BridgeTarget::Landing => {
            let from = parse_period(&f.fiscal_from)
                .ok_or_else(|| invalid("consolidation.errors.period", f.fiscal_from.clone()))?;
            let mut q = f.query(
                versions.clone(),
                vec![Dim::Family, Dim::Account, Dim::Entity, Dim::Period],
            );
            q.from = f.fiscal_from.clone();
            q.to = f.fiscal_to.clone();
            let cube = consolidate(data, &q, scope)?;
            let last = cube
                .cells
                .iter()
                .filter(|c| c.values.get(1).is_some_and(|v| *v != 0))
                .filter_map(|c| parse_period(&c.key[3]))
                .max();
            let closed = last.unwrap_or(from - 1);
            for c in &cube.cells {
                let Some(p) = parse_period(&c.key[3]) else {
                    continue;
                };
                let key = (c.key[0].clone(), c.key[1].clone(), c.key[2].clone());
                let (r, v) = (c.values[0], c.values.get(1).copied().unwrap_or(0));
                add(&mut leaves, key.clone(), 0, r);
                add(&mut leaves, key, 1, if p <= closed { v } else { r });
            }
            let compare_to = last.map_or_else(|| f.fiscal_from.clone(), format_period);
            (
                (f.fiscal_from.clone(), f.fiscal_to.clone()),
                (f.fiscal_from.clone(), compare_to),
                last.map(format_period),
                cube,
            )
        }
    };

    let mut by_line: BTreeMap<String, i64> = BTreeMap::new();
    let mut by_entity: BTreeMap<String, i64> = BTreeMap::new();
    let (mut start, mut end) = (0_i64, 0_i64);
    for ((family, account, entity), [r, v]) in &leaves {
        start = start.saturating_add(*r);
        end = end.saturating_add(*v);
        let delta = v.saturating_sub(*r);
        let code = if is_system(family) {
            account.clone()
        } else {
            family.clone()
        };
        let e = by_line.entry(code).or_default();
        *e = e.saturating_add(delta);
        let e = by_entity.entry(entity.clone()).or_default();
        *e = e.saturating_add(delta);
    }

    let vpm: Vec<BridgeVpm> = if req.target == BridgeTarget::Compare {
        let report = variance_report(
            data,
            &VarianceRequest {
                perimeter: f.perimeter.clone(),
                from: f.from.clone(),
                to: f.to.clone(),
                reference: f.reference.clone(),
                compare: f.compare.clone(),
                mode: f.mode,
                allocation: f.allocation,
                alignment: f.alignment,
            },
            scope,
        )?;
        report
            .rows
            .into_iter()
            .filter_map(|r| {
                let s = r.vpm?;
                Some(BridgeVpm {
                    family: r.family,
                    account: r.account?,
                    driver: s.driver,
                    qty_reference: s.qty_reference,
                    qty_compare: s.qty_compare,
                    reference: r.reference,
                    compare: r.compare,
                    variance: r.compare - r.reference,
                    volume: s.volume,
                    mix: s.mix,
                    price: s.price,
                })
            })
            .collect()
    } else {
        Vec::new()
    };

    let variance = end.saturating_sub(start);
    let landing = req.target == BridgeTarget::Landing;
    let mut key = String::from("dashboard.bridge.headline.");
    key.push_str(match (landing, variance.signum()) {
        (false, 0) => "inLine",
        (false, 1) => "above",
        (false, _) => "below",
        (true, 0) => "landingInLine",
        (true, 1) => "landingAbove",
        (true, _) => "landingBelow",
    });
    let mut headline = Headline::new(&key)
        .money("variance", variance.saturating_abs())
        .bps("pct", variance_bps(start, variance).unwrap_or(0).saturating_abs())
        .version("reference", &f.reference);
    let driver = by_line
        .iter()
        .filter(|(_, v)| **v != 0 && (**v > 0) == (variance > 0))
        .max_by_key(|(_, v)| v.unsigned_abs());
    if let (Some((code, _)), true) = (driver, variance != 0) {
        headline = headline.line("driver", code);
        headline.key.push_str("Driver");
    }

    let q = Query::new(
        data,
        &super::super::types::ConsolidationRequest {
            from: compare_range.0.clone(),
            to: compare_range.1.clone(),
            ..f.query(versions, vec![])
        },
        scope,
    )?;
    let by_line_steps: Vec<(String, i64)> = by_line.into_iter().collect();
    Ok(BridgeReport {
        currency: cube.currency.clone(),
        reference: f.reference.clone(),
        compare: f.compare.clone(),
        target: req.target,
        reference_from: reference_range.0,
        reference_to: reference_range.1,
        compare_from: compare_range.0,
        compare_to: compare_range.1,
        last_actual,
        headline,
        start,
        end,
        by_line: waterfall(start, end, by_line_steps),
        by_entity: waterfall(start, end, by_entity.into_iter().collect()),
        by_effect: effect_steps(start, end, &vpm),
        vpm,
        warnings: cube.warnings,
        sources: collect(data, &q),
    })
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    fn vpm(volume: i64, mix: i64, price: i64) -> BridgeVpm {
        BridgeVpm {
            family: "REVENUE".into(),
            account: "7111".into(),
            driver: "STU".into(),
            qty_reference: 0,
            qty_compare: 0,
            reference: 0,
            compare: 0,
            variance: 0,
            volume,
            mix,
            price,
        }
    }

    #[test]
    fn effects_add_up_with_the_other_lines() {
        let steps = effect_steps(1_000, 1_500, &[vpm(200, -50, 100), vpm(10, 0, 0)]);
        let codes: Vec<&str> = steps.iter().map(|s| s.code.as_str()).collect();
        assert_eq!(
            codes,
            ["REFERENCE", "VOLUME", "MIX", "PRICE", "OTHER_LINES", "COMPARE"]
        );
        let deltas: i64 = steps
            .iter()
            .filter(|s| s.kind == BridgeStepKind::Delta)
            .map(|s| s.amount)
            .sum();
        assert_eq!(1_000 + deltas, 1_500);
        assert_eq!(steps[4].amount, 500 - 210 + 50 - 100);
    }

    #[test]
    fn no_effects_without_a_linked_account() {
        assert!(effect_steps(1, 2, &[]).is_empty());
    }
}
