//! What the KPI pages share (EX-D07, EX-K03): the cards to compute (library
//! and custom KPIs), the statement amounts of the dashboard filters by BU and
//! month, the evaluation of a card on a group of BUs, and the targets.

use std::collections::{BTreeMap, HashSet};

use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use super::super::dataset::{format_period, parse_period, Prepared};
use super::super::formula::{evaluate, parse, Expr, Figures, Frame, Selector, Slot};
use super::super::rows::Query;
use super::super::types::{Dim, ResultCube};
use super::super::{consolidate, invalid};
use super::kpi_figures::{Book, Entry};
use super::kpi_library::{KpiDirection, SectorKpiUnit, LIBRARY};
use super::DashboardRequest;
use crate::error::AppError;
use crate::project::settings::KpiTarget;
use crate::security::permissions::Scope;

/// A KPI to compute: a card of the library or a custom KPI.
pub(super) struct Card {
    pub code: String,
    pub sector: String,
    pub unit: SectorKpiUnit,
    pub per: Option<String>,
    pub direction: KpiDirection,
    pub formula: String,
    pub custom: bool,
    pub expr: Expr,
}

/// The library, then the custom KPIs of the project (formulas that no longer
/// parse are left out).
pub(super) fn cards(data: &Prepared) -> Vec<Card> {
    let library = LIBRARY.iter().map(|k| {
        (
            k.code.to_owned(),
            k.sector.to_owned(),
            k.unit,
            k.per.map(str::to_owned),
            k.direction,
            k.formula.to_owned(),
            false,
        )
    });
    let custom = data.settings.custom_kpis.iter().map(|k| {
        (
            k.code.clone(),
            k.sector.clone(),
            k.unit,
            k.per.clone(),
            k.direction,
            k.formula.clone(),
            true,
        )
    });
    library
        .chain(custom)
        .filter_map(|(code, sector, unit, per, direction, formula, custom)| {
            let expr = parse(&formula).ok()?;
            Some(Card {
                code,
                sector,
                unit,
                per,
                direction,
                formula,
                custom,
                expr,
            })
        })
        .collect()
}

fn round(x: Decimal) -> Option<i64> {
    i64::try_from(x.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)).ok()
}

/// A formula value in the unit of the indicator: basis points, cents (per
/// unit) or hundredths of a unit.
pub(super) fn scaled(unit: SectorKpiUnit, x: Decimal) -> Option<i64> {
    let scale = match unit {
        SectorKpiUnit::Percent => 10_000,
        SectorKpiUnit::Money | SectorKpiUnit::MoneyPerUnit | SectorKpiUnit::Quantity => 100,
    };
    round(x.checked_mul(Decimal::from(scale))?)
}

pub(super) fn drivers_of(expr: &Expr) -> Vec<String> {
    expr.selectors()
        .into_iter()
        .filter_map(|s| match s {
            Selector::Driver(code) => Some(code),
            _ => None,
        })
        .collect()
}

/// Months of an evaluation.
pub(super) struct Span {
    pub from: i32,
    pub to: i32,
    pub fiscal_from: i32,
}

pub(super) fn value(
    unit: SectorKpiUnit,
    expr: &Expr,
    fig: &dyn Figures,
    slot: Slot,
    span: &Span,
) -> Option<i64> {
    let frame = Frame {
        slot,
        from: span.from,
        to: span.to,
        fiscal_from: span.fiscal_from,
    };
    scaled(unit, evaluate(expr, fig, &frame)?)
}

/// The dashboard filters, resolved once for every KPI of a page.
pub(super) struct Ctx {
    pub q: Query,
    /// Versions of the reference, the compared version and N-1.
    pub versions: [Option<u16>; 3],
    /// Months added to read the reference and the compared version (N-1
    /// is read twelve months earlier by its own queries).
    pub shifts: [i32; 3],
    pub fy_from: i32,
    pub fy_to: i32,
    pub book: Book,
    pub cube: ResultCube,
    /// BUs of the perimeter.
    pub bus: Vec<u32>,
}

impl Ctx {
    pub fn new(data: &Prepared, req: &DashboardRequest, scope: &Scope) -> Result<Self, AppError> {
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
        let (book, cube) = book(data, req, scope, (q.from.min(fy_from), q.to.max(fy_to)))?;
        let bus = q
            .bu_in
            .iter()
            .enumerate()
            .filter(|(_, inside)| **inside)
            .filter_map(|(i, _)| u32::try_from(i).ok())
            .collect();
        let shifts = [q.shift_of(r), q.shift_of(c), 0];
        Ok(Ctx {
            q,
            versions: [Some(r), Some(c), prior],
            shifts,
            fy_from,
            fy_to,
            book,
            cube,
            bus,
        })
    }

    /// The analysed months.
    pub fn range(&self) -> Span {
        Span {
            from: self.q.from,
            to: self.q.to,
            fiscal_from: self.fy_from,
        }
    }

    /// BUs of the perimeter in a section (`ALL` or a sector).
    pub fn section_bus(&self, data: &Prepared, sector: &str) -> HashSet<u32> {
        self.bus
            .iter()
            .copied()
            .filter(|b| sector == super::ALL_SECTORS || sector_of(data, *b) == sector)
            .collect()
    }

    /// Target of an amount KPI, for the whole fiscal year, prorated over the
    /// months analysed.
    pub fn prorated(&self, unit: SectorKpiUnit, target: i64) -> i64 {
        if unit != SectorKpiUnit::Money {
            return target;
        }
        let months = i64::from((self.q.to - self.q.from + 1).max(0));
        let year = i64::from(self.fy_to - self.fy_from + 1).max(1);
        round(Decimal::from(target) * Decimal::from(months) / Decimal::from(year)).unwrap_or(target)
    }
}

pub(super) fn entity_of(data: &Prepared, bu: u32) -> Option<&crate::project::model::Entity> {
    data.bu_entity
        .get(bu as usize)
        .and_then(|e| data.entities.get(*e as usize))
}

pub(super) fn sector_of(data: &Prepared, bu: u32) -> String {
    entity_of(data, bu).map(|e| e.sector.clone()).unwrap_or_default()
}

/// Statement amounts by BU, family, account and month, for the reference
/// and the compared version over `months`, and for the previous year
/// twelve months earlier.
fn book(
    data: &Prepared,
    req: &DashboardRequest,
    scope: &Scope,
    months: (i32, i32),
) -> Result<(Book, ResultCube), AppError> {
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
        // N-1 is read twelve months earlier, never aligned.
        pq.align_to = None;
        pq.from = format_period(months.0 - 12);
        pq.to = format_period(months.1 - 12);
        for c in consolidate(data, &pq, scope)?.cells {
            push(&c.key, 2, &c.values[..c.values.len().min(1)]);
        }
    }
    Ok((out, main))
}

/// Position of a value against its target (decision of 05/12/2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum KpiTargetStatus {
    /// Up or down KPI: the target is reached.
    Met,
    Missed,
    /// KPI read against a target: within the tolerance, or outside.
    Within,
    Outside,
}

pub(super) fn target_status(
    direction: KpiDirection,
    value: Option<i64>,
    target: Option<i64>,
    tolerance_bps: i32,
) -> Option<KpiTargetStatus> {
    let (v, t) = (value?, target?);
    Some(match direction {
        KpiDirection::Up if v >= t => KpiTargetStatus::Met,
        KpiDirection::Down if v <= t => KpiTargetStatus::Met,
        KpiDirection::Up | KpiDirection::Down => KpiTargetStatus::Missed,
        KpiDirection::Target => {
            let gap = i128::from(v) - i128::from(t);
            let allowed = i128::from(t).abs() * i128::from(tolerance_bps) / 10_000;
            if gap.abs() <= allowed {
                KpiTargetStatus::Within
            } else {
                KpiTargetStatus::Outside
            }
        }
    })
}

/// Target of a KPI for one entity (its own, else the one of every entity),
/// or for every entity (`None`).
pub(super) fn target_for<'a>(data: &'a Prepared, kpi: &str, entity: Option<&str>) -> Option<&'a KpiTarget> {
    let all = || {
        data.settings
            .kpi_targets
            .iter()
            .find(|t| t.kpi == kpi && t.entity.is_empty())
    };
    match entity {
        Some(e) => data
            .settings
            .kpi_targets
            .iter()
            .find(|t| t.kpi == kpi && t.entity == e)
            .or_else(all),
        None => all(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_in_the_unit_of_the_indicator() {
        let d = |s: &str| s.parse::<Decimal>().unwrap_or_default();
        assert_eq!(scaled(SectorKpiUnit::MoneyPerUnit, d("411.52")), Some(41_152));
        assert_eq!(scaled(SectorKpiUnit::Percent, d("0.33333")), Some(3_333));
        assert_eq!(scaled(SectorKpiUnit::Quantity, d("4.75")), Some(475));
        assert_eq!(scaled(SectorKpiUnit::Money, d("-12.345")), Some(-1_235));
    }

    #[test]
    fn compares_with_the_target_in_the_direction_of_the_kpi() {
        use KpiTargetStatus::*;
        assert_eq!(
            target_status(KpiDirection::Up, Some(105), Some(100), 0),
            Some(Met)
        );
        assert_eq!(
            target_status(KpiDirection::Up, Some(95), Some(100), 0),
            Some(Missed)
        );
        assert_eq!(
            target_status(KpiDirection::Down, Some(95), Some(100), 0),
            Some(Met)
        );
        assert_eq!(
            target_status(KpiDirection::Down, Some(101), Some(100), 0),
            Some(Missed)
        );
        // ±5 % of 1 000 = 50.
        assert_eq!(
            target_status(KpiDirection::Target, Some(1_050), Some(1_000), 500),
            Some(Within)
        );
        assert_eq!(
            target_status(KpiDirection::Target, Some(949), Some(1_000), 500),
            Some(Outside)
        );
        assert_eq!(
            target_status(KpiDirection::Target, Some(-1_040), Some(-1_000), 500),
            Some(Within)
        );
        assert_eq!(target_status(KpiDirection::Up, None, Some(100), 0), None);
        assert_eq!(target_status(KpiDirection::Up, Some(1), None, 0), None);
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
