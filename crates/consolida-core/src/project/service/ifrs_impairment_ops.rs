//! IAS 36 impairment tests of the goodwill (v1.9.4): one unit per
//! subsidiary integrated with a goodwill, tested at the closing with the
//! hypotheses entered in the IFRS settings, or prefilled from its result.
//! An impairment validated at an earlier closing is carried forward
//! (v2.1.0, IAS 36 §124).

use std::collections::BTreeMap;

use crate::balance::Entry;
use crate::ifrs::impairment::{self, Test, Unit};
use crate::ifrs::{Proposal, Settings};
use crate::statutory::{self, Link};

use super::{err, ProjectService, ServiceResult};

/// What the tests of a closing are computed from.
pub(super) struct Scope<'a> {
    pub entities: &'a [String],
    pub entries: &'a [Entry],
    pub closing: &'a str,
    pub fiscal_start: &'a str,
    /// First month without goodwill amortization (IFRS 3 transition).
    pub transition: &'a str,
    /// Impairment validated at an earlier closing per subsidiary, and the
    /// part of it validated before the fiscal year.
    pub carried: &'a BTreeMap<String, (i64, i64)>,
}

/// Months from the start of the fiscal year to the closing, included.
fn months(start: &str, closing: &str) -> u32 {
    let ym =
        |s: &str| -> Option<(i32, u32)> { Some((s.get(0..4)?.parse().ok()?, s.get(5..7)?.parse().ok()?)) };
    match (ym(start), ym(closing)) {
        (Some(a), Some(b)) => {
            let n = i64::from(b.0 - a.0) * 12 + i64::from(b.1) - i64::from(a.1) + 1;
            u32::try_from(n.clamp(0, 12)).unwrap_or(0)
        }
        _ => 0,
    }
}

/// The tests of the units of a perimeter.
pub(super) fn tests(scope: &Scope, links: &[Link], settings: &Settings) -> ServiceResult<Vec<Test>> {
    let links: Vec<Link> = links
        .iter()
        .filter(|l| scope.entities.contains(&l.holder) && scope.entities.contains(&l.subsidiary))
        .cloned()
        .collect();
    if links.is_empty() {
        return Ok(Vec::new());
    }
    let p = statutory::perimeter(scope.entities, &links, scope.closing, scope.fiscal_start)
        .map_err(|e| err("INVALID_INPUT", e.key()))?;
    let n = months(scope.fiscal_start, scope.closing);
    Ok(statutory::ifrs_goodwill(&p, scope.transition)
        .into_iter()
        .filter(|(_, g)| *g > 0)
        .map(|(entity, goodwill)| {
            let (net_assets, result) = statutory::net_assets(scope.entries, &entity);
            let (carried, carried_before) = scope.carried.get(&entity).copied().unwrap_or((0, 0));
            let unit = Unit {
                carried,
                carried_before,
                interest_bps: p.row(&entity).map_or(0, |r| r.interest_bps),
                entity,
                goodwill,
                net_assets,
                result,
                months: n,
            };
            impairment::test(&unit, settings.impairment.get(&unit.entity))
        })
        .collect())
}

impl ProjectService {
    /// The proposals of the tests (an impairment only when the value in use
    /// falls below the carrying amount).
    pub(super) fn impairment_proposals(tests: &[Test]) -> Vec<Proposal> {
        tests.iter().filter_map(impairment::propose).collect()
    }
}

#[cfg(test)]
mod unit_tests {
    use super::months;

    #[test]
    fn months_of_the_year_to_date() {
        assert_eq!(months("2026-09", "2027-03"), 7);
        assert_eq!(months("2027-01", "2027-12"), 12);
        assert_eq!(months("2027-01", "2028-06"), 12);
        assert_eq!(months("x", "2027-01"), 0);
    }
}
