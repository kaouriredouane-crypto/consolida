//! Customer data of the demo (fictitious, v1.8.0), sized on account 3421
//! of R2027 at each month end: the two universities have a customer
//! ledger whose open items equal the balance at the last closing; the
//! clinic has monthly aged balances computed elsewhere, 2 % short of the
//! balance (the gap the reconciliation shows); the holding has none.

use std::collections::BTreeMap;

use super::service::{DunningAction, ProjectService, ServiceResult, POSITIONS_KIND};
use crate::assets;
use crate::demo::facts::{CURRENT_FY, LAST_ACTUAL_MONTH};
use crate::demo::views::period;
use crate::receivables::follow::{DunningLevel, ProvisionRule};
use crate::receivables::{AgedLine, AgedSnapshot, Ledger, LedgerEntry, BUCKETS};

/// Share of the open items per bucket, basis points.
const PROFILE: [i64; BUCKETS] = [4_500, 2_500, 1_200, 700, 600, 300, 200];
/// Days past due of the open items of each bucket.
const PAST_DUE: [i64; BUCKETS] = [-15, 20, 45, 75, 130, 270, 420];
/// Weight of each customer: a few large debtors, then a long tail.
const WEIGHTS: [i64; 12] = [22, 16, 12, 10, 8, 7, 6, 5, 5, 4, 3, 2];
const LEDGER_ENTITIES: [&str; 2] = ["UA", "UB"];
const AGED_ENTITY: &str = "CC";

fn customer(i: usize) -> String {
    format!("C{:03}", i + 1)
}

/// `total` split by `weights`, the remainder on the first part.
fn split(total: i64, weights: &[i64]) -> Vec<i64> {
    let sum: i64 = weights.iter().sum();
    let mut out: Vec<i64> = weights.iter().map(|w| total * w / sum.max(1)).collect();
    if let Some(first) = out.first_mut() {
        *first += total - weights.iter().map(|w| total * w / sum.max(1)).sum::<i64>();
    }
    out
}

/// Aged amounts of `total`, per customer and bucket.
fn aged_lines(total: i64) -> Vec<AgedLine> {
    let per_bucket = split(total, &PROFILE);
    let mut lines: Vec<AgedLine> = (0..WEIGHTS.len())
        .map(|i| AgedLine {
            customer: customer(i),
            ..AgedLine::default()
        })
        .collect();
    for (b, amount) in per_bucket.iter().enumerate() {
        for (i, part) in split(*amount, &WEIGHTS).into_iter().enumerate() {
            lines[i].buckets[b] += part;
        }
    }
    lines
}

fn names(prefix: &str) -> BTreeMap<String, String> {
    (0..WEIGHTS.len())
        .map(|i| (customer(i), format!("{prefix} fictif {:02}", i + 1)))
        .collect()
}

/// A ledger whose open items at `close` are `lines`, with a year of
/// invoices paid 40 days after their date before it.
fn ledger(entity: &str, total: i64, close: i64) -> Ledger {
    let mut entries = Vec::new();
    let mut row = 2u32;
    let mut push = |entries: &mut Vec<LedgerEntry>,
                    c: &str,
                    piece: String,
                    date: i64,
                    due: Option<i64>,
                    amount: i64,
                    letter: Option<String>| {
        entries.push(LedgerEntry {
            customer: c.to_owned(),
            piece,
            date: assets::date(date),
            due: due.map(assets::date),
            amount,
            letter,
            row,
        });
        row += 1;
    };
    // Paid invoices: about 70 days of sales outstanding.
    let monthly = total * 30 / 70;
    let mut n = 0;
    for m in 1..=12i64 {
        let date = close - 30 * m - 15;
        if date + 40 > close {
            continue;
        }
        for (i, amount) in split(monthly, &WEIGHTS).into_iter().enumerate() {
            n += 1;
            let c = customer(i);
            let letter = Some(format!("L{n:04}"));
            push(
                &mut entries,
                &c,
                format!("FA-{n:05}"),
                date,
                Some(date + 30),
                amount,
                letter.clone(),
            );
            push(
                &mut entries,
                &c,
                format!("RG-{n:05}"),
                date + 40,
                None,
                -amount,
                letter,
            );
        }
    }
    // Open items at the closing.
    for line in aged_lines(total) {
        for (b, amount) in line.buckets.iter().enumerate().filter(|(_, a)| **a > 0) {
            n += 1;
            let due = close - PAST_DUE[b];
            push(
                &mut entries,
                &line.customer,
                format!("FA-{n:05}"),
                due - 30,
                Some(due),
                *amount,
                None,
            );
        }
    }
    // A partial payment, not matched: set against the oldest invoices.
    if let Some(first) = entries.iter().find(|e| e.letter.is_none()).cloned() {
        n += 1;
        let part = first.amount / 4;
        push(
            &mut entries,
            &first.customer,
            format!("FA-{n:05}"),
            close - 60,
            Some(close - 30),
            part,
            None,
        );
        push(
            &mut entries,
            &first.customer,
            format!("RG-{n:05}"),
            close - 10,
            None,
            -part,
            None,
        );
    }
    Ledger {
        entity: entity.to_owned(),
        batch: 0,
        names: names("Étudiant"),
        entries,
    }
}

pub(super) fn demo_receivables(service: &mut ProjectService) -> ServiceResult<()> {
    // (entity, month) → 3421 of R2027.
    let mut clients: BTreeMap<(String, String), i64> = BTreeMap::new();
    for f in service
        .repository_mut()
        .active_facts(POSITIONS_KIND, "R2027")
        .map_err(super::service::store_error)?
    {
        if f.data.source_code == "3421" {
            *clients
                .entry((f.data.entity.clone(), f.data.period.clone()))
                .or_default() += f.data.cents;
        }
    }
    let closing = period(CURRENT_FY, LAST_ACTUAL_MONTH);
    for entity in LEDGER_ENTITIES {
        let (Some(total), Some(close)) = (
            clients.get(&(entity.to_owned(), closing.clone())),
            assets::month_end(&closing),
        ) else {
            continue;
        };
        service.put_ledger(&ledger(entity, *total, close))?;
    }
    for ((entity, month), total) in clients.iter().filter(|((e, _), _)| e == AGED_ENTITY) {
        let Some(at) = assets::month_end(month) else {
            continue;
        };
        service.put_aged(&AgedSnapshot {
            entity: entity.clone(),
            date: assets::date(at),
            batch: 0,
            names: names("Patient"),
            lines: aged_lines(total - total / 50),
        })?;
    }
    // Provision exceptions and reminders already sent (v1.8.1).
    let action = |level, date: &str, comment: &str| DunningAction {
        level,
        date: date.to_owned(),
        comment: comment.to_owned(),
    };
    service.seed_follow(
        "UA",
        "C003",
        Some((ProvisionRule::Exclude, "Bourse d'État : règlement garanti")),
        None,
    )?;
    service.seed_follow(
        "CC",
        "C001",
        Some((ProvisionRule::Rate(5_000), "Dossier en litige avec l'assureur")),
        Some(action(
            DunningLevel::Second,
            "2027-03-10",
            "Relance écrite à l'assureur",
        )),
    )?;
    service.seed_follow(
        "UA",
        "C001",
        None,
        Some(action(
            DunningLevel::Second,
            "2027-03-15",
            "Appel à la famille, promesse de règlement fin avril",
        )),
    )?;
    service.seed_follow(
        "UA",
        "C002",
        None,
        Some(action(DunningLevel::First, "2027-02-20", "Courriel de relance")),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::receivables::age;

    #[test]
    fn the_demo_ledger_ages_to_the_balance() {
        let close = assets::month_end("2027-03").unwrap_or(0);
        let l = ledger("UA", 123_456_789, close);
        let lines = age(&l.entries, close);
        let total: i64 = lines.iter().map(AgedLine::total).sum();
        assert_eq!(total, 123_456_789);
        assert!(lines.iter().all(|x| x.credit == 0));
        let over: i64 = lines.iter().map(|x| x.buckets[6]).sum();
        assert!(over > 0);
    }
}
