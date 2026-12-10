//! Balance-sheet positions of the demo (fictitious, v1.5.0): for each
//! actual version and entity, a closing balance sheet (at the end of
//! every month of the current year since v1.6.0) sized on the entity's
//! revenue and balanced against its result (the bank account
//! takes the difference), with intragroup accounts towards the holding.
//! The clinic's account at the holding differs by 5 000 MAD: the
//! deliberate reciprocity gap of the consolidated balance.

use std::collections::BTreeMap;

use super::data::{BatchSummary, ImportBatch, NewFact};
use super::service::{store_error, ProjectService, ServiceResult, POSITIONS_KIND};
use crate::demo::data::{BuRole, BUS};
use crate::demo::facts::{CURRENT_FY, LAST_ACTUAL_MONTH, PRIOR_FY};
use crate::demo::views::period;
use crate::statutory::Link;

const HOLDING: &str = "HO";
/// Shares of the revenue, in basis points: (code, label, bps).
const LINES: &[(&str, &str, i64)] = &[
    ("1111", "Capital social", -3_000),
    ("1140", "Réserve légale", -300),
    ("1161", "Report à nouveau", -700),
    ("1481", "Emprunts auprès des établissements de crédit", -1_500),
    ("2321", "Bâtiments", 5_500),
    ("2332", "Matériel et outillage", 2_000),
    ("2832", "Amortissements des constructions", -1_200),
    ("3421", "Clients", 1_200),
    ("4411", "Fournisseurs", -800),
    ("4452", "État — impôts et taxes", -300),
];
/// Start-up costs still on the balance sheet of the school (v1.9.1),
/// written off by the IFRS restatements (IAS 38).
const NON_VALUES_ENTITY: &str = "UB";
const NON_VALUES: &[(&str, &str, i64)] = &[
    ("2111", "Frais de constitution", 150),
    ("2811", "Amortissements des frais préliminaires", -60),
];
/// Intragroup account of a subsidiary towards the holding (bps).
const IC_BPS: i64 = 200;
/// Gap left on the clinic's account at the holding (cents).
const IC_GAP: i64 = 500_000;

/// (code, label, cents, partner).
type DemoLine = (String, String, i64, Option<String>);

fn bu_of(entity: &str) -> &'static str {
    BUS.iter()
        .find(|b| b.entity == entity && b.role == BuRole::Support)
        .or_else(|| BUS.iter().find(|b| b.entity == entity))
        .map_or("", |b| b.code)
}

/// Register of the demo (v1.9.0): (subsidiary, % held, acquisition,
/// cost / held capital in %, goodwill years). The equity at acquisition is
/// the capital of the subsidiary; its reserves came after.
const LINKS: &[(&str, u32, &str, i64, u32)] = &[
    ("UA", 10_000, "2019-09-01", 100, 0),
    ("UB", 8_500, "2021-09-01", 130, 10),
    ("CC", 10_000, "2023-01-01", 115, 20),
];

/// Holding links of the demo, sized on the capital of each subsidiary.
fn demo_links(base: &BTreeMap<String, (i64, i64)>) -> Vec<Link> {
    LINKS
        .iter()
        .filter_map(|(sub, bps, acquired, premium, years)| {
            let capital = base.get(*sub)?.0 * 3_000 / 10_000;
            Some(Link {
                holder: HOLDING.into(),
                subsidiary: (*sub).into(),
                interest_bps: *bps,
                control_bps: *bps,
                joint: false,
                acquired: (*acquired).into(),
                cost_cents: capital * i64::from(*bps) / 10_000 * premium / 100,
                equity_cents: capital,
                goodwill_years: *years,
            })
        })
        .collect()
}

pub(super) fn demo_positions(service: &mut ProjectService, now_ms: i64) -> ServiceResult<()> {
    let at = super::time::iso8601(now_ms);
    let base = sums(service, "R2027", &period(CURRENT_FY, LAST_ACTUAL_MONTH))?;
    let links = demo_links(&base);
    for (version, fy, first, last) in [
        ("R2026", PRIOR_FY, 11u8, 11u8),
        ("R2027", CURRENT_FY, 0, LAST_ACTUAL_MONTH),
    ] {
        let mut facts: Vec<NewFact> = Vec::new();
        for month in first..=last {
            month_positions(
                service,
                version,
                &period(fy, month),
                month,
                last,
                &links,
                &mut facts,
            )?;
        }
        let periods: Vec<String> = (first..=last).map(|m| period(fy, m)).collect();
        let batch = ImportBatch {
            id: 0,
            kind: POSITIONS_KIND.into(),
            file_name: "Bilan de démonstration (fictif)".into(),
            file_sha256: String::new(),
            sheet: String::new(),
            mode: "ADD".into(),
            rows_read: facts.len() as u32,
            facts: facts.len() as u32,
            status: "ACTIVE".into(),
            created_at: at.clone(),
            created_by: "admin".into(),
            cancelled_at: None,
            cancelled_by: None,
            summary: BatchSummary {
                versions: vec![version.into()],
                periods,
                total_cents: facts.iter().map(|f| f.cents).sum(),
                ..BatchSummary::default()
            },
        };
        service
            .repository_mut()
            .insert_import(&batch, &facts, &[])
            .map_err(store_error)?;
    }
    for l in &links {
        service.put_participation(l)?;
    }
    Ok(())
}

/// (entity) → (revenue, result debit − credit) up to the closing.
fn sums(
    service: &mut ProjectService,
    version: &str,
    closing: &str,
) -> ServiceResult<BTreeMap<String, (i64, i64)>> {
    let mut sums: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for f in service
        .repository_mut()
        .active_facts("AMOUNTS", version)
        .map_err(store_error)?
    {
        if f.data.period.as_str() > closing {
            continue;
        }
        let product = f.data.account.as_deref().is_some_and(|a| a.starts_with('7'));
        let s = sums.entry(f.data.entity.clone()).or_default();
        if product {
            s.0 += f.data.cents;
            s.1 -= f.data.cents;
        } else {
            s.1 += f.data.cents;
        }
    }
    Ok(sums)
}

/// Positions of every entity at the end of `month` (0-based in the year).
fn month_positions(
    service: &mut ProjectService,
    version: &str,
    closing: &str,
    month: u8,
    last: u8,
    links: &[Link],
    facts: &mut Vec<NewFact>,
) -> ServiceResult<()> {
    let sums = sums(service, version, closing)?;
    let mut holding_ic: Vec<(String, i64)> = Vec::new();
    let mut lines: BTreeMap<String, Vec<DemoLine>> = BTreeMap::new();
    for (entity, (cumulated, _)) in &sums {
        // Sized on the revenue of the whole period to the last closing, so
        // that the balance sheet stays steady from one month to the next.
        let revenue = cumulated * (i64::from(last) + 1) / (i64::from(month) + 1);
        let list = lines.entry(entity.clone()).or_default();
        for (code, label, bps) in LINES {
            list.push(((*code).into(), (*label).into(), revenue * bps / 10_000, None));
        }
        if entity == NON_VALUES_ENTITY {
            for (code, label, bps) in NON_VALUES {
                list.push(((*code).into(), (*label).into(), revenue * bps / 10_000, None));
            }
        }
        if entity != HOLDING {
            let due = revenue * IC_BPS / 10_000;
            list.push((
                "4481".into(),
                "Dettes envers le holding".into(),
                -due,
                Some(HOLDING.into()),
            ));
            let booked = if entity == "CC" { due + IC_GAP } else { due };
            holding_ic.push((entity.clone(), booked));
        }
    }
    if let Some(list) = lines.get_mut(HOLDING) {
        for l in links {
            list.push((
                "2511".into(),
                format!("Titres de participation {}", l.subsidiary),
                l.cost_cents,
                None,
            ));
        }
        for (entity, cents) in holding_ic {
            list.push((
                "3481".into(),
                format!("Créances sur {entity}"),
                cents,
                Some(entity),
            ));
        }
    }
    for (entity, list) in lines {
        let result = sums.get(&entity).map_or(0, |s| s.1);
        // Σ positions + result = 0: the bank takes the difference.
        let bank = -result - list.iter().map(|l| l.2).sum::<i64>();
        for (code, label, cents, partner) in
            list.into_iter()
                .chain([("5141".into(), "Banques".into(), bank, None)])
        {
            facts.push(NewFact {
                version: version.into(),
                entity: entity.clone(),
                bu: bu_of(&entity).into(),
                account: None,
                period: closing.to_owned(),
                cents,
                partner,
                source_code: code,
                source_label: label,
                row: facts.len() as u32 + 2,
            });
        }
    }
    Ok(())
}
