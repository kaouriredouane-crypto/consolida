//! Accounting invariants of CLAUDE.md §6, checked with proptest on random
//! groups (entities, BUs, intragroup flows, cascades of allocation keys).

use proptest::prelude::*;

use super::rows::{Ledger, Line, Query};
use super::tests::{bu, chart, entity, fact, version};
use super::*;
use crate::project::data::Fact;
use crate::project::settings::{AllocationKey, AllocationTarget, ProjectSettings};

const ACCOUNTS: [&str; 4] = ["7111", "7127", "6131", "6137"];
const PERIODS: [&str; 3] = ["2026-09", "2026-10", "2026-11"];

/// (source bu, method, targets with share).
type KeySpec = (usize, u8, Vec<(usize, i32)>);

#[derive(Debug, Clone)]
struct Spec {
    /// BUs per entity (1..=3), for 2..=4 entities.
    bus: Vec<usize>,
    /// (bu, account, period, version, cents, partner entity).
    facts: Vec<(usize, usize, usize, usize, i64, Option<usize>)>,
    /// (source bu, method, targets with share) — sources ordered.
    keys: Vec<KeySpec>,
}

fn spec() -> impl Strategy<Value = Spec> {
    prop::collection::vec(1usize..=3, 2..=4).prop_flat_map(|bus| {
        let n_bu: usize = bus.iter().sum();
        let n_ent = bus.len();
        let facts = prop::collection::vec(
            (
                0..n_bu,
                0..ACCOUNTS.len(),
                0..PERIODS.len(),
                0..2usize,
                -2_000_000i64..20_000_000,
                prop::option::of(0..n_ent),
            ),
            0..60,
        );
        let keys = prop::collection::vec(
            (
                0..n_bu,
                0u8..2,
                prop::collection::vec((0..n_bu, 0i32..10_000), 1..4),
            ),
            0..3,
        );
        (Just(bus), facts, keys).prop_map(|(bus, facts, keys)| Spec { bus, facts, keys })
    })
}

fn build(s: &Spec) -> Dataset {
    let mut entities = Vec::new();
    let mut bus = Vec::new();
    let mut owner = Vec::new();
    for (e, count) in s.bus.iter().enumerate() {
        let code = format!("E{e}");
        entities.push(entity(&code, "MAD"));
        for b in 0..*count {
            bus.push(bu(&format!("B{e}{b}"), &code, "PRODUCTIVE"));
            owner.push(e);
        }
    }
    let amounts: Vec<Fact> = s
        .facts
        .iter()
        .enumerate()
        .map(|(i, &(b, a, p, v, cents, partner))| {
            let e = owner[b];
            fact(
                i as i64 + 1,
                ["B", "R"][v],
                &format!("E{e}"),
                &bus[b].code,
                Some(ACCOUNTS[a]),
                PERIODS[p],
                cents,
                partner.filter(|x| *x != e).map(|x| format!("E{x}")).as_deref(),
            )
        })
        .collect();
    let keys = s
        .keys
        .iter()
        .enumerate()
        .map(|(i, (source, method, targets))| AllocationKey {
            code: format!("K{i}"),
            name: format!("K{i}"),
            method: if *method == 0 { "REVENUE" } else { "FIXED" }.into(),
            driver: None,
            source_bu: bus[*source].code.clone(),
            targets: targets
                .iter()
                .map(|(t, share)| AllocationTarget {
                    bu: bus[*t].code.clone(),
                    share_bps: Some(*share),
                })
                .collect(),
            cascade_order: i as u32 + 1,
            active: true,
        })
        .collect();
    Dataset {
        currency: "MAD".into(),
        entities,
        bus,
        settings: ProjectSettings {
            accounts: chart(),
            allocation_keys: keys,
            versions: vec![version("B", "BUDGET_INITIAL"), version("R", "REALISE")],
            ..ProjectSettings::default()
        },
        amounts,
        drivers: Vec::new(),
    }
}

fn req(mode: ConsolidationMode, allocation: bool, dims: Vec<Dim>) -> ConsolidationRequest {
    ConsolidationRequest {
        perimeter: Perimeter::Holding,
        from: PERIODS[0].into(),
        to: PERIODS[2].into(),
        versions: vec!["B".into(), "R".into()],
        mode,
        allocation,
        dims,
        align_to: None,
    }
}

fn sum_by(cube: &ResultCube, keep: &[usize]) -> std::collections::BTreeMap<(Vec<String>, usize), i64> {
    let mut out = std::collections::BTreeMap::new();
    for c in &cube.cells {
        let k: Vec<String> = keep.iter().map(|i| c.key[*i].clone()).collect();
        for (v, x) in c.values.iter().enumerate() {
            *out.entry((k.clone(), v)).or_insert(0) += x;
        }
    }
    out.retain(|_, v| *v != 0);
    out
}

fn modes() -> [(ConsolidationMode, bool); 4] {
    [
        (ConsolidationMode::Aggregated, false),
        (ConsolidationMode::Consolidated, false),
        (ConsolidationMode::Aggregated, true),
        (ConsolidationMode::Consolidated, true),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// §6.1 and §6.2: Σ BU of an entity = entity total, Σ entities = total,
    /// for each account, month and version, in every mode.
    #[test]
    fn bus_sum_to_entities_and_entities_to_the_holding(s in spec()) {
        let data = Prepared::new(build(&s));
        for (mode, allocation) in modes() {
            let fine = consolidate(&data, &req(mode, allocation, vec![Dim::Entity, Dim::Bu, Dim::Account, Dim::Period]), &Scope::all()).unwrap();
            let by_entity = consolidate(&data, &req(mode, allocation, vec![Dim::Entity, Dim::Account, Dim::Period]), &Scope::all()).unwrap();
            prop_assert_eq!(sum_by(&fine, &[0, 2, 3]), sum_by(&by_entity, &[0, 1, 2]));
            let holding = consolidate(&data, &req(mode, allocation, vec![Dim::Account, Dim::Period]), &Scope::all()).unwrap();
            prop_assert_eq!(sum_by(&by_entity, &[1, 2]), sum_by(&holding, &[0, 1]));
            prop_assert_eq!(&fine.totals, &holding.totals);
        }
    }

    /// §6.3: aggregated − eliminations = consolidated; eliminated income =
    /// eliminated charge; the gap is on its own line and equals the table.
    #[test]
    fn eliminations_are_balanced_and_the_gap_is_isolated(s in spec()) {
        let data = Prepared::new(build(&s));
        let agg = consolidate(&data, &req(ConsolidationMode::Aggregated, false, vec![Dim::Account]), &Scope::all()).unwrap();
        let cons = consolidate(&data, &req(ConsolidationMode::Consolidated, false, vec![Dim::Account]), &Scope::all()).unwrap();
        prop_assert_eq!(&agg.totals, &cons.totals);
        let q = Query::new(&data, &req(ConsolidationMode::Consolidated, false, vec![]), &Scope::all()).unwrap();
        let ledger = Ledger::build(&data, &q);
        for v in 0..2 {
            let (mut income, mut charge, mut reclass, mut diff) = (0i64, 0i64, 0i64, 0i64);
            for r in ledger.rows.iter().filter(|r| r.version == v) {
                match (r.origin, r.line) {
                    (Origin::Elimination, _) if r.is_income(&data) => income += r.cents,
                    (Origin::Elimination, _) => charge += r.cents,
                    (Origin::IcReclass, Line::IcDiff) => { reclass += r.cents; diff += r.cents; }
                    (Origin::IcReclass, _) => reclass += r.cents,
                    _ => {}
                }
            }
            prop_assert_eq!(income, -charge);
            prop_assert_eq!(reclass, 0);
            let gaps: i64 = cons.reciprocity.iter().filter(|r| r.version == ["B", "R"][v]).map(|r| r.gap).sum();
            prop_assert_eq!(diff, gaps);
            let line: i64 = cons.cells.iter().filter(|c| c.key[0] == LINE_IC_DIFF).map(|c| c.values[v]).sum();
            prop_assert_eq!(line, gaps);
            // Consolidated = aggregated + eliminations + reclassifications, per account.
            for c in &agg.cells {
                let delta: i64 = ledger.rows.iter()
                    .filter(|r| r.version == v && r.origin != Origin::Fact && matches!(r.line, Line::Account(a) if data.accounts[a as usize].code == c.key[0]))
                    .map(|r| r.cents).sum();
                let after: i64 = cons.cells.iter().filter(|x| x.key == c.key).map(|x| x.values[v]).sum();
                prop_assert_eq!(c.values[v] + delta, after);
            }
        }
    }

    /// §6.4: an allocation creates or destroys no cent.
    #[test]
    fn allocations_create_no_cent(s in spec()) {
        let data = Prepared::new(build(&s));
        for mode in [ConsolidationMode::Aggregated, ConsolidationMode::Consolidated] {
            let plain = consolidate(&data, &req(mode, false, vec![]), &Scope::all()).unwrap();
            let alloc = consolidate(&data, &req(mode, true, vec![Dim::Account]), &Scope::all()).unwrap();
            prop_assert_eq!(&plain.totals, &alloc.totals);
            for step in &alloc.allocations {
                if step.warning.is_none() {
                    prop_assert_eq!(step.shares.iter().map(|x| x.cents).sum::<i64>(), step.amount);
                }
            }
            for v in 0..2 {
                let line: i64 = alloc.cells.iter().filter(|c| c.key[0] == LINE_ALLOCATED).map(|c| c.values[v]).sum();
                prop_assert_eq!(line, 0);
            }
        }
    }

    /// §6.6: the margin is computed on complete BUs only; with the BUs
    /// with charges or income only, it gives back the result.
    #[test]
    fn coverage_partitions_the_result(s in spec()) {
        let data = Prepared::new(build(&s));
        for mode in [ConsolidationMode::Aggregated, ConsolidationMode::Consolidated] {
            let cube = consolidate(&data, &req(mode, false, vec![]), &Scope::all()).unwrap();
            for (v, c) in cube.coverage.iter().enumerate() {
                prop_assert_eq!(c.margin_complete_scope + c.unallocated_costs + c.unmatched_revenue, cube.totals[v]);
                prop_assert_eq!(c.complete.len() + c.charges_only.len() + c.revenue_only.len() + c.empty.len(), data.bus.len());
            }
        }
    }

    /// §6.8: every cell is traceable to its source lines.
    #[test]
    fn every_cell_drills_down_to_its_value(s in spec()) {
        let data = Prepared::new(build(&s));
        for (mode, allocation) in modes() {
            let query = req(mode, allocation, vec![Dim::Bu, Dim::Account]);
            let cube = consolidate(&data, &query, &Scope::all()).unwrap();
            for c in cube.cells.iter().take(12) {
                for (v, code) in ["B", "R"].iter().enumerate() {
                    let d = drill(&data, &DrillRequest { query: query.clone(), version: (*code).into(), key: c.key.clone() }, &Scope::all()).unwrap();
                    prop_assert_eq!(d.total, c.values[v]);
                    prop_assert!(d.lines.iter().filter(|l| l.origin == Origin::Fact).all(|l| l.fact.is_some() && l.row.is_some()));
                }
            }
        }
    }
}
