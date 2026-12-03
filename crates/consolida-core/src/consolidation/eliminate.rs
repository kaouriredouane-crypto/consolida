//! Step 4 of ARCHITECTURE §5.2 (EX-C10 to EX-C12): intragroup flows whose
//! two entities are in the perimeter. For each seller, buyer, version and
//! month, the reconciled amount `min(|income|, |charge|)` is eliminated on
//! both sides; what remains on either side is moved to the line « Écart de
//! réciprocité intragroupe », never absorbed. The result is unchanged.

use std::collections::{BTreeMap, HashMap};

use rust_decimal::Decimal;

use super::dataset::{format_period, Prepared};
use super::rows::{Line, Query, Row};
use super::types::{Origin, ReciprocityRow, ReciprocityStatus};
use crate::money::{allocate_largest_remainder, Money};

/// Splits `amount` over the rows at `idx`, by the size of their amounts.
fn spread(rows: &[Row], idx: &[usize], amount: i64) -> Vec<(usize, i64)> {
    if amount == 0 || idx.is_empty() {
        return Vec::new();
    }
    let weights: Vec<Decimal> = idx
        .iter()
        .map(|i| Decimal::from(rows.get(*i).map_or(0, |r| r.cents).unsigned_abs()))
        .collect();
    match allocate_largest_remainder(Money::from_cents(amount), &weights) {
        Ok(parts) => idx.iter().copied().zip(parts.iter().map(|m| m.cents())).collect(),
        // All weights zero: the first row carries it.
        Err(_) => vec![(idx[0], amount)],
    }
}

fn reconciled(revenue: i64, charge: i64) -> i64 {
    if revenue.signum() != charge.signum() {
        return 0;
    }
    revenue.signum() * revenue.abs().min(charge.abs())
}

/// Gap threshold of a seller: its entity threshold, else the default one.
fn threshold(data: &Prepared, entity: &str) -> i64 {
    let t = &data.settings.thresholds;
    t.iter()
        .find(|x| x.scope == "ENTITY" && x.target == entity)
        .or_else(|| t.iter().find(|x| x.scope == "DEFAULT"))
        .map_or(0, |x| x.abs_cents)
}

#[derive(Default)]
struct Pair {
    revenue: Vec<usize>,
    charge: Vec<usize>,
}

#[derive(Default)]
struct Sum {
    revenue: i64,
    charge: i64,
    eliminated: i64,
    gap_periods: Vec<String>,
}

/// Adds the elimination rows to `rows` and returns the reciprocity table.
pub(crate) fn run(data: &Prepared, q: &Query, rows: &mut Vec<Row>) -> Vec<ReciprocityRow> {
    let mut entity_in = vec![false; data.entities.len()];
    for (bu, inside) in q.bu_in.iter().enumerate() {
        if *inside {
            if let Some(e) = data
                .bu_entity
                .get(bu)
                .and_then(|e| entity_in.get_mut(*e as usize))
            {
                *e = true;
            }
        }
    }
    // (version, period, seller, buyer) → rows.
    let mut pairs: HashMap<(usize, i32, u32, u32), Pair> = HashMap::new();
    for (i, r) in rows.iter().enumerate() {
        let (Some(partner), Origin::Fact) = (r.partner, r.origin) else {
            continue;
        };
        if !entity_in.get(partner as usize).copied().unwrap_or(false) {
            continue;
        }
        if r.is_income(data) {
            pairs
                .entry((r.version, r.period, r.entity, partner))
                .or_default()
                .revenue
                .push(i);
        } else {
            pairs
                .entry((r.version, r.period, partner, r.entity))
                .or_default()
                .charge
                .push(i);
        }
    }
    let mut keys: Vec<_> = pairs.keys().copied().collect();
    keys.sort_unstable();
    let mut table: BTreeMap<(usize, u32, u32), Sum> = BTreeMap::new();
    let mut extra = Vec::new();
    for key in keys {
        let Some(pair) = pairs.get(&key) else { continue };
        let revenue: i64 = pair.revenue.iter().map(|i| rows[*i].cents).sum();
        // Charges are negative impacts: the declared charge is the opposite.
        let charge: i64 = -pair.charge.iter().map(|i| rows[*i].cents).sum::<i64>();
        let m = reconciled(revenue, charge);
        let mut push = |i: usize, cents: i64, line: Option<Line>, origin: Origin| {
            let src = rows[i];
            extra.push(Row {
                cents,
                line: line.unwrap_or(src.line),
                origin,
                ..src
            });
        };
        for (i, part) in spread(rows, &pair.revenue, m) {
            push(i, -part, None, Origin::Elimination);
        }
        for (i, part) in spread(rows, &pair.charge, m) {
            push(i, part, None, Origin::Elimination);
        }
        for (i, part) in spread(rows, &pair.revenue, revenue - m) {
            push(i, -part, None, Origin::IcReclass);
            push(i, part, Some(Line::IcDiff), Origin::IcReclass);
        }
        for (i, part) in spread(rows, &pair.charge, charge - m) {
            push(i, part, None, Origin::IcReclass);
            push(i, -part, Some(Line::IcDiff), Origin::IcReclass);
        }
        let (version, period, seller, buyer) = key;
        let sum = table.entry((version, seller, buyer)).or_default();
        sum.revenue += revenue;
        sum.charge += charge;
        sum.eliminated += m;
        if revenue != charge {
            sum.gap_periods.push(format_period(period));
        }
    }
    rows.extend(extra);
    let code = |e: u32| {
        data.entities
            .get(e as usize)
            .map_or_else(String::new, |x| x.code.clone())
    };
    table
        .into_iter()
        .map(|((version, seller, buyer), s)| {
            let gap = s.revenue - s.charge;
            let seller = code(seller);
            let status = if gap == 0 {
                ReciprocityStatus::Matched
            } else if gap.abs() <= threshold(data, &seller) {
                ReciprocityStatus::WithinThreshold
            } else {
                ReciprocityStatus::OverThreshold
            };
            ReciprocityRow {
                version: q.version_codes.get(version).cloned().unwrap_or_default(),
                seller,
                buyer: code(buyer),
                revenue: s.revenue,
                charge: s.charge,
                gap,
                eliminated: s.eliminated,
                status,
                gap_periods: s.gap_periods,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconciled_amount_is_the_smaller_side() {
        assert_eq!(reconciled(1_000, 800), 800);
        assert_eq!(reconciled(800, 1_000), 800);
        assert_eq!(reconciled(1_000, 0), 0);
        assert_eq!(reconciled(-500, -300), -300);
        assert_eq!(reconciled(500, -300), 0);
    }
}
