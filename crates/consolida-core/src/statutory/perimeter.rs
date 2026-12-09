//! Perimeter: percentages of interest and control, method of each entity.

use std::collections::{BTreeMap, BTreeSet};

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use super::{year_month, Link, Method, PerimeterNote, PerimeterRow, StatutoryError};

/// Perimeter with the exact fractions used by the consolidation.
#[derive(Debug, Clone)]
pub struct Perimeter {
    pub rows: Vec<PerimeterRow>,
    /// Exact percentage of interest of each entity (0..=1).
    pub interest: BTreeMap<String, Decimal>,
    /// Indexes of the links active at the closing.
    pub active: Vec<usize>,
    /// Active links (copies), in register order.
    pub links: Vec<Link>,
}

impl Perimeter {
    pub fn row(&self, entity: &str) -> Option<&PerimeterRow> {
        self.rows.iter().find(|r| r.entity == entity)
    }
    pub fn interest_of(&self, entity: &str) -> Decimal {
        self.interest.get(entity).copied().unwrap_or_default()
    }
}

/// Entities ordered so that each holder comes before its subsidiaries.
pub(super) fn order(entities: &[String], links: &[Link]) -> Result<Vec<String>, StatutoryError> {
    let mut indegree: BTreeMap<&str, usize> = entities.iter().map(|e| (e.as_str(), 0)).collect();
    for l in links {
        *indegree.entry(l.subsidiary.as_str()).or_default() += 1;
    }
    let mut ready: Vec<&str> = entities
        .iter()
        .map(String::as_str)
        .filter(|e| indegree.get(e) == Some(&0))
        .collect();
    let mut out = Vec::with_capacity(entities.len());
    while let Some(e) = ready.first().copied() {
        ready.remove(0);
        out.push(e.to_owned());
        for l in links.iter().filter(|l| l.holder == e) {
            if let Some(d) = indegree.get_mut(l.subsidiary.as_str()) {
                *d -= 1;
                if *d == 0 {
                    ready.push(l.subsidiary.as_str());
                }
            }
        }
    }
    match indegree
        .iter()
        .find(|(e, d)| **d > 0 && !out.iter().any(|o| o == *e))
    {
        Some((e, _)) => Err(StatutoryError::Cycle((*e).to_owned())),
        None => Ok(out),
    }
}

fn bps(d: Decimal) -> u32 {
    (d * Decimal::from(10_000)).round().to_u32().unwrap_or(0)
}

/// Whether a link is acquired at or before the closing month.
fn active(l: &Link, closing: (i32, u32)) -> bool {
    year_month(&l.acquired).is_some_and(|a| a <= closing)
}

/// Perimeter of `entities` at the closing month `closing` (YYYY-MM).
pub fn perimeter(
    entities: &[String],
    links: &[Link],
    closing: &str,
    fiscal_start: &str,
) -> Result<Perimeter, StatutoryError> {
    let close = year_month(closing).ok_or_else(|| StatutoryError::Date(closing.to_owned()))?;
    let start = year_month(fiscal_start).unwrap_or((close.0, 1));
    let ordered = order(entities, links)?;
    let active_idx: Vec<usize> = links
        .iter()
        .enumerate()
        .filter(|(_, l)| active(l, close) && entities.contains(&l.holder) && entities.contains(&l.subsidiary))
        .map(|(i, _)| i)
        .collect();
    let act: Vec<&Link> = active_idx.iter().filter_map(|i| links.get(*i)).collect();
    let registered: BTreeSet<&str> = links.iter().map(|l| l.subsidiary.as_str()).collect();
    let holders: BTreeSet<&str> = links.iter().map(|l| l.holder.as_str()).collect();
    let mut interest: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut method: BTreeMap<String, Method> = BTreeMap::new();
    let mut rows = Vec::new();
    for e in &ordered {
        let mine: Vec<&&Link> = act.iter().filter(|l| &l.subsidiary == e).collect();
        let (m, i, control, note) = if mine.is_empty() {
            if registered.contains(e.as_str()) {
                (
                    Method::Excluded,
                    Decimal::ZERO,
                    0,
                    Some(PerimeterNote::AcquiredLater),
                )
            } else if links.is_empty() || holders.contains(e.as_str()) {
                (Method::Parent, Decimal::ONE, 10_000, None)
            } else {
                // A stand-alone entity of a non-empty register is outside the group.
                (Method::Excluded, Decimal::ZERO, 0, Some(PerimeterNote::NotHeld))
            }
        } else {
            let controlling = |h: &str| {
                matches!(
                    method.get(h),
                    Some(Method::Parent | Method::Full | Method::Proportional)
                )
            };
            let exclusive = |h: &str| matches!(method.get(h), Some(Method::Parent | Method::Full));
            let i: Decimal = mine
                .iter()
                .map(|l| {
                    interest.get(&l.holder).copied().unwrap_or_default()
                        * Decimal::new(l.interest_bps.into(), 4)
                })
                .sum();
            let control: u32 = mine
                .iter()
                .filter(|l| controlling(&l.holder))
                .map(|l| l.control_bps)
                .sum::<u32>()
                .min(10_000);
            let joint = mine.iter().any(|l| l.joint && exclusive(&l.holder));
            let m = if joint {
                Method::Proportional
            } else if control > 5_000 {
                Method::Full
            } else if control >= 2_000 {
                Method::Equity
            } else {
                Method::Excluded
            };
            let in_year = mine
                .iter()
                .filter_map(|l| year_month(&l.acquired))
                .any(|a| a >= start);
            let note = match m {
                Method::Excluded => Some(PerimeterNote::NoInfluence),
                _ if in_year => Some(PerimeterNote::AcquiredInYear),
                _ => None,
            };
            (m, i, control, note)
        };
        let factor = match m {
            Method::Parent | Method::Full => Decimal::ONE,
            Method::Proportional => i,
            Method::Equity | Method::Excluded => Decimal::ZERO,
        };
        interest.insert(e.clone(), i);
        method.insert(e.clone(), m);
        rows.push(PerimeterRow {
            entity: e.clone(),
            method: m,
            interest_bps: bps(i),
            control_bps: control,
            factor_bps: bps(factor),
            holders: mine.iter().map(|l| l.holder.clone()).collect(),
            note,
        });
    }
    // Keep the order of the project for the display.
    rows.sort_by_key(|r| entities.iter().position(|e| e == &r.entity));
    Ok(Perimeter {
        rows,
        interest,
        links: act.into_iter().cloned().collect(),
        active: active_idx,
    })
}

/// Exact integration factor of each entity.
pub(super) fn factors(p: &Perimeter) -> BTreeMap<String, Decimal> {
    p.rows
        .iter()
        .map(|r| {
            let f = match r.method {
                Method::Parent | Method::Full => Decimal::ONE,
                Method::Proportional => p.interest_of(&r.entity),
                Method::Equity | Method::Excluded => Decimal::ZERO,
            };
            (r.entity.clone(), f)
        })
        .collect()
}
