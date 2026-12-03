//! Step 5 of ARCHITECTURE §5.2 (EX-C22): step-down allocation of support
//! BUs, in cascade order. Decisions of the owner (03/12/2026): the **net**
//! result of the source BU is allocated (charges − income), on the
//! dedicated line « Charges de structure réparties »; the weights (income
//! or driver) are taken over the displayed period and version.
//!
//! Computed on the whole holding (a BU receives its share even when the
//! source BU is outside the perimeter); the caller keeps the rows of the
//! perimeter. No cent is created or destroyed (largest remainder).

use std::collections::{BTreeMap, HashMap};

use rust_decimal::{Decimal, RoundingStrategy};

use super::dataset::{format_period, Prepared};
use super::rows::{Line, Query, Row, NONE};
use super::types::{AllocationShare, AllocationStep, EngineWarning, Origin};
use crate::money::{allocate_largest_remainder, Money};

/// Weight of a target BU for a driver key, over the months of `group`.
pub(crate) fn driver_weight(
    data: &Prepared,
    version: u16,
    bu: u32,
    driver: u32,
    group: (i32, i32),
) -> Decimal {
    let mut by_month: BTreeMap<i32, i64> = BTreeMap::new();
    for d in data.drivers.iter().filter(|d| {
        d.version == version && d.bu == bu && d.driver == driver && d.period >= group.0 && d.period <= group.1
    }) {
        *by_month.entry(d.period).or_default() += d.value;
    }
    if by_month.is_empty() {
        return Decimal::ZERO;
    }
    let agg = data.driver_agg.get(driver as usize).map_or("SUM", String::as_str);
    match agg {
        "AVG" => {
            let sum: i64 = by_month.values().sum();
            Decimal::from(sum)
                .checked_div(Decimal::from(by_month.len() as i64))
                .unwrap_or(Decimal::ZERO)
        }
        "LAST" => by_month
            .values()
            .next_back()
            .map_or(Decimal::ZERO, |v| Decimal::from(*v)),
        _ => Decimal::from(by_month.values().sum::<i64>()),
    }
    .max(Decimal::ZERO)
}

fn whole(d: Decimal) -> i64 {
    i64::try_from(d.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)).unwrap_or(0)
}

/// Returns the steps, the allocation rows (all BUs) and the warnings.
pub(crate) fn run(
    data: &Prepared,
    q: &Query,
    base: &[Row],
) -> (Vec<AllocationStep>, Vec<Row>, Vec<EngineWarning>) {
    let groups: Vec<(i32, i32)> = if q.by_period {
        (q.from..=q.to).map(|p| (p, p)).collect()
    } else {
        vec![(q.from, q.to)]
    };
    let mut keys: Vec<(usize, &crate::project::settings::AllocationKey)> = data
        .settings
        .allocation_keys
        .iter()
        .enumerate()
        .filter(|(_, k)| k.active && data.bu_ix.contains_key(&k.source_bu))
        .collect();
    keys.sort_by_key(|(_, k)| (k.cascade_order, k.code.clone()));

    let mut steps = Vec::new();
    let mut out = Vec::new();
    let mut warnings = Vec::new();
    for (vpos, &version) in q.versions.iter().enumerate() {
        let vcode = q.version_codes.get(vpos).cloned().unwrap_or_default();
        for &group in &groups {
            let mut net: HashMap<u32, i64> = HashMap::new();
            let mut income: HashMap<u32, i64> = HashMap::new();
            for r in base
                .iter()
                .filter(|r| r.version == vpos && r.period >= group.0 && r.period <= group.1)
            {
                *net.entry(r.bu).or_default() += r.cents;
                if r.origin == super::types::Origin::Fact && r.is_income(data) {
                    *income.entry(r.bu).or_default() += r.cents;
                }
            }
            let period = if q.by_period {
                format_period(group.0)
            } else {
                String::new()
            };
            let row_period = group.1;
            for &(kix, key) in &keys {
                let Some(&source) = data.bu_ix.get(&key.source_bu) else {
                    continue;
                };
                let amount = net.get(&source).copied().unwrap_or(0);
                if amount == 0 {
                    continue;
                }
                let driver = key.driver.as_ref().and_then(|d| data.driver_ix.get(d).copied());
                let targets: Vec<(u32, Decimal)> =
                    key.targets
                        .iter()
                        .filter_map(|t| {
                            let bu = *data.bu_ix.get(&t.bu)?;
                            if bu == source {
                                return None;
                            }
                            let w = match key.method.as_str() {
                                "FIXED" => Decimal::from(t.share_bps.unwrap_or(0).max(0)),
                                "DRIVER" => driver
                                    .map_or(Decimal::ZERO, |d| driver_weight(data, version, bu, d, group)),
                                _ => Decimal::from(income.get(&bu).copied().unwrap_or(0).max(0)),
                            };
                            Some((bu, w))
                        })
                        .collect();
                let weights: Vec<Decimal> = targets.iter().map(|t| t.1).collect();
                let mut step = AllocationStep {
                    version: vcode.clone(),
                    key: key.code.clone(),
                    order: key.cascade_order,
                    method: key.method.clone(),
                    source_bu: key.source_bu.clone(),
                    period: period.clone(),
                    amount,
                    shares: Vec::new(),
                    warning: None,
                };
                let Ok(parts) = allocate_largest_remainder(Money::from_cents(amount), &weights) else {
                    step.warning = Some("consolidation.warnings.emptyKey".into());
                    let w = EngineWarning::EmptyKey {
                        key: key.code.clone(),
                        version: vcode.clone(),
                    };
                    if !warnings.contains(&w) {
                        warnings.push(w);
                    }
                    steps.push(step);
                    continue;
                };
                let entity_of = |bu: u32| data.bu_entity.get(bu as usize).copied().unwrap_or(NONE);
                let row = |bu: u32, cents: i64, origin: Origin| Row {
                    version: vpos,
                    entity: entity_of(bu),
                    bu,
                    line: Line::Allocated,
                    period: row_period,
                    cents,
                    origin,
                    fact: NONE,
                    fx: NONE,
                    partner: None,
                    key: kix as u32,
                    income: false,
                };
                out.push(row(source, -amount, Origin::AllocatedOut));
                net.insert(source, 0);
                for ((bu, w), part) in targets.iter().zip(parts.iter().map(|m| m.cents())) {
                    *net.entry(*bu).or_default() += part;
                    step.shares.push(AllocationShare {
                        bu: data
                            .bus
                            .get(*bu as usize)
                            .map_or_else(String::new, |b| b.code.clone()),
                        weight: whole(*w),
                        cents: part,
                    });
                    if part != 0 {
                        out.push(row(*bu, part, Origin::AllocatedIn));
                    }
                }
                steps.push(step);
            }
        }
    }
    (steps, out, warnings)
}
