//! Volume checks of the finance modules added in v1.5 to v1.9 (audit v2.0).
//!
//! The volumes are well above what a holding keeps (a large group has a few
//! thousand assets and some tens of thousands of open customer lines). The
//! thresholds hold in debug builds, as run on every pull request; the shipped
//! application (release build) is several times faster.

use std::time::Instant;

use consolida_core::assets::{depreciation_at, month_end, plan, Asset, Method};
use consolida_core::balance::{consolidate, Entry};
use consolida_core::receivables::{age, sales, LedgerEntry};

const ENTITIES: usize = 20;

fn entities() -> Vec<String> {
    (0..ENTITIES).map(|e| format!("E{e:02}")).collect()
}

/// 20 entities × 2 500 accounts, with intragroup balances on 411/441.
fn balance_entries() -> Vec<Entry> {
    let mut out = Vec::new();
    for (e, entity) in entities().iter().enumerate() {
        for a in 0..2_500_i64 {
            let class = 1 + a % 7;
            out.push(Entry {
                entity: entity.clone(),
                code: format!("{class}{:04}", 1_000 + a),
                partner: None,
                cents: (a * 7_919 + e as i64 * 104_729) % 50_000_000 - 25_000_000,
            });
        }
        let partner = format!("E{:02}", (e + 1) % ENTITIES);
        out.push(Entry {
            entity: entity.clone(),
            code: "34110".into(),
            partner: Some(partner.clone()),
            cents: 1_000_000,
        });
        out.push(Entry {
            entity: partner,
            code: "44110".into(),
            partner: Some(entity.clone()),
            cents: -1_000_000,
        });
    }
    out
}

#[test]
fn consolidated_balance_of_fifty_thousand_lines_in_less_than_a_second() {
    let entries = balance_entries();
    let start = Instant::now();
    let balance = consolidate(&entities(), &entries, 4);
    let elapsed = start.elapsed();
    assert!(!balance.lines.is_empty() && balance.pairs.len() == ENTITIES);
    eprintln!("{elapsed:?}");
    assert!(elapsed.as_millis() < 1_000, "{elapsed:?}");
}

fn asset(i: i64) -> Asset {
    let year = 2010 + i % 15;
    Asset {
        entity: format!("E{:02}", i % ENTITIES as i64),
        code: format!("IMM{i:06}"),
        label: format!("Bien {i}"),
        account: ["2332", "2340", "2351", "2355"][(i % 4) as usize].into(),
        in_service: format!("{year}-{:02}-{:02}", 1 + i % 12, 1 + i % 28),
        cost: 1_000_000 + (i * 7_919) % 500_000_000,
        life_months: [36, 60, 120, 240][(i % 4) as usize],
        method: if i % 5 == 0 {
            Method::Declining
        } else {
            Method::Linear
        },
        disposal_date: (i % 17 == 0).then(|| "2025-06-30".to_string()),
        disposal_price: (i % 17 == 0).then_some(100_000),
    }
}

#[test]
fn twenty_thousand_assets_planned_and_valued_in_less_than_two_seconds() {
    let register: Vec<Asset> = (0..20_000).map(asset).collect();
    let at = month_end("2026-12").unwrap_or_default();
    let start = Instant::now();
    let mut years = 0;
    let mut total = 0_i64;
    for a in &register {
        years += plan(a, 1).len();
        total += depreciation_at(a, 1, at);
    }
    let elapsed = start.elapsed();
    assert!(years > 20_000 && total > 0);
    eprintln!("{elapsed:?}");
    assert!(elapsed.as_millis() < 2_000, "{elapsed:?}");
}

#[test]
fn ageing_of_two_hundred_thousand_ledger_lines_in_less_than_two_seconds() {
    let entries: Vec<LedgerEntry> = (0..200_000_u32)
        .map(|i| {
            let month = 1 + i % 12;
            let day = 1 + i % 28;
            LedgerEntry {
                customer: format!("C{:05}", i % 5_000),
                piece: format!("F{i:07}"),
                date: format!("2026-{month:02}-{day:02}"),
                due: Some(format!("2026-{:02}-{day:02}", (month % 12) + 1)),
                amount: if i % 3 == 2 {
                    -50_000
                } else {
                    120_000 + i64::from(i % 997) * 100
                },
                letter: (i % 4 == 0).then(|| format!("L{}", i / 4)),
                row: i + 2,
            }
        })
        .collect();
    let at = month_end("2026-12").unwrap_or_default();
    let start = Instant::now();
    let aged = age(&entries, at);
    let invoiced = sales(&entries, at);
    let elapsed = start.elapsed();
    assert!(!aged.is_empty() && !invoiced.is_empty());
    eprintln!("{elapsed:?}");
    assert!(elapsed.as_millis() < 2_000, "{elapsed:?}");
}
