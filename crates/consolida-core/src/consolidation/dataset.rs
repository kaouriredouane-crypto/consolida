//! The data a query runs on: structure, reference data and active facts,
//! interned once (codes → indexes) and sorted by version and month, so that
//! a query on a million facts only scans integers.

use std::collections::HashMap;

use super::fx::Rates;
use crate::project::data::Fact;
use crate::project::model::{BusinessUnit, Entity};
use crate::project::settings::ProjectSettings;

/// Raw inputs, as read from the repository.
#[derive(Debug, Clone, Default)]
pub struct Dataset {
    /// Consolidation currency (the holding's).
    pub currency: String,
    pub entities: Vec<Entity>,
    pub bus: Vec<BusinessUnit>,
    pub settings: ProjectSettings,
    /// Active amount facts of every version (cents, as imported).
    pub amounts: Vec<Fact>,
    /// Active driver facts of every version (hundredths).
    pub drivers: Vec<Fact>,
}

/// Sentinel account index of a line « à classer ».
pub(crate) const NO_ACCOUNT: u32 = u32::MAX;

#[derive(Debug, Clone)]
pub(crate) struct AccountInfo {
    pub code: String,
    pub income: bool,
    pub family: String,
    /// Level-1 ancestor.
    pub rubric: String,
}

#[derive(Debug, Clone)]
pub(crate) struct VersionInfo {
    pub code: String,
    /// `AVG`, `BUDGET` or `CLOSE` (PRD EX-C31).
    pub rate_type: String,
}

/// An interned amount fact.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PFact {
    /// Index in [`Prepared::sources`].
    pub src: u32,
    pub version: u16,
    pub entity: u32,
    pub bu: u32,
    pub account: u32,
    pub period: i32,
    pub cents: i64,
    /// Intragroup partner (column or rule), when the flow is intragroup.
    pub partner: Option<u32>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PDriver {
    pub version: u16,
    pub bu: u32,
    pub driver: u32,
    pub period: i32,
    pub value: i64,
}

/// Interned, query-ready dataset (kept in the service cache).
#[derive(Debug, Clone)]
pub struct Prepared {
    pub(crate) currency: String,
    pub(crate) entities: Vec<Entity>,
    pub(crate) bus: Vec<BusinessUnit>,
    pub(crate) bu_entity: Vec<u32>,
    pub(crate) entity_ix: HashMap<String, u32>,
    pub(crate) bu_ix: HashMap<String, u32>,
    pub(crate) accounts: Vec<AccountInfo>,
    pub(crate) versions: Vec<VersionInfo>,
    pub(crate) version_ix: HashMap<String, u16>,
    /// Sorted by (version, period).
    pub(crate) facts: Vec<PFact>,
    pub(crate) sources: Vec<Fact>,
    pub(crate) drivers: Vec<PDriver>,
    pub(crate) driver_ix: HashMap<String, u32>,
    /// `SUM`, `AVG` or `LAST`, by driver index.
    pub(crate) driver_agg: Vec<String>,
    pub(crate) settings: ProjectSettings,
    pub(crate) rates: Rates,
}

/// `AAAA-MM` → months since year 0.
pub(crate) fn parse_period(p: &str) -> Option<i32> {
    let (y, m) = p.split_once('-')?;
    if y.len() != 4 || m.len() != 2 {
        return None;
    }
    let y: i32 = y.parse().ok()?;
    let m: i32 = m.parse().ok()?;
    (1..=12).contains(&m).then_some(y * 12 + m - 1)
}

pub(crate) fn format_period(n: i32) -> String {
    format!("{:04}-{:02}", n.div_euclid(12), n.rem_euclid(12) + 1)
}

/// Default rate type of a kind of version: budget rate for budgets and
/// scenarios, monthly average for actuals and landings.
pub(crate) fn default_rate_type(kind: &str) -> &'static str {
    match kind {
        "BUDGET_INITIAL" | "BUDGET_REVISE" | "SCENARIO" => "BUDGET",
        _ => "AVG",
    }
}

impl Prepared {
    pub fn new(d: Dataset) -> Self {
        let entity_ix: HashMap<String, u32> = d
            .entities
            .iter()
            .enumerate()
            .map(|(i, e)| (e.code.clone(), i as u32))
            .collect();
        let bu_ix: HashMap<String, u32> = d
            .bus
            .iter()
            .enumerate()
            .map(|(i, b)| (b.code.clone(), i as u32))
            .collect();
        let bu_entity = d
            .bus
            .iter()
            .map(|b| entity_ix.get(&b.entity).copied().unwrap_or(u32::MAX))
            .collect();

        let by_code: HashMap<&str, &crate::project::settings::Account> =
            d.settings.accounts.iter().map(|a| (a.code.as_str(), a)).collect();
        let rubric = |code: &str| -> String {
            let mut current = code;
            for _ in 0..8 {
                match by_code.get(current).and_then(|a| a.parent.as_deref()) {
                    Some(p) if by_code.contains_key(p) => current = p,
                    _ => break,
                }
            }
            current.to_owned()
        };
        let accounts: Vec<AccountInfo> = d
            .settings
            .accounts
            .iter()
            .map(|a| AccountInfo {
                code: a.code.clone(),
                income: a.nature == "PRODUIT",
                family: a.family.clone(),
                rubric: rubric(&a.code),
            })
            .collect();
        let account_ix: HashMap<&str, u32> = accounts
            .iter()
            .enumerate()
            .map(|(i, a)| (a.code.as_str(), i as u32))
            .collect();

        let versions: Vec<VersionInfo> = d
            .settings
            .versions
            .iter()
            .map(|v| VersionInfo {
                code: v.code.clone(),
                rate_type: v
                    .fx_rate_type
                    .clone()
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| default_rate_type(&v.kind).to_owned()),
            })
            .collect();
        let version_ix: HashMap<String, u16> = versions
            .iter()
            .enumerate()
            .map(|(i, v)| (v.code.clone(), i as u16))
            .collect();

        // Intragroup rules: (entity, account) → partner (None: column).
        let mut ic_rules: HashMap<(u32, u32), Option<u32>> = HashMap::new();
        for r in &d.settings.ic_rules {
            if let (Some(&e), Some(&a)) = (entity_ix.get(&r.entity), account_ix.get(r.account.as_str())) {
                let partner = r.partner.as_ref().and_then(|p| entity_ix.get(p).copied());
                ic_rules.insert((e, a), partner);
            }
        }

        let mut facts = Vec::with_capacity(d.amounts.len());
        for (i, f) in d.amounts.iter().enumerate() {
            let n = &f.data;
            let (Some(&version), Some(&entity), Some(&bu), Some(period)) = (
                version_ix.get(&n.version),
                entity_ix.get(&n.entity),
                bu_ix.get(&n.bu),
                parse_period(&n.period),
            ) else {
                continue;
            };
            let account = n
                .account
                .as_deref()
                .and_then(|a| account_ix.get(a).copied())
                .unwrap_or(NO_ACCOUNT);
            let column = n.partner.as_ref().and_then(|p| entity_ix.get(p).copied());
            let partner = match ic_rules.get(&(entity, account)) {
                Some(Some(p)) => Some(*p),
                Some(None) | None => column,
            }
            .filter(|p| *p != entity);
            facts.push(PFact {
                src: i as u32,
                version,
                entity,
                bu,
                account,
                period,
                cents: n.cents,
                partner,
            });
        }
        facts.sort_by_key(|f| (f.version, f.period));

        let driver_ix: HashMap<String, u32> = d
            .settings
            .drivers
            .iter()
            .enumerate()
            .map(|(i, u)| (u.code.clone(), i as u32))
            .collect();
        let driver_agg = d.settings.drivers.iter().map(|u| u.agg_mode.clone()).collect();
        let drivers = d
            .drivers
            .iter()
            .filter_map(|f| {
                let n = &f.data;
                Some(PDriver {
                    version: *version_ix.get(&n.version)?,
                    bu: *bu_ix.get(&n.bu)?,
                    driver: *driver_ix.get(n.account.as_deref()?)?,
                    period: parse_period(&n.period)?,
                    value: n.cents,
                })
            })
            .collect();

        let rates = Rates::new(&d.settings.rates);
        Self {
            currency: d.currency,
            entities: d.entities,
            bus: d.bus,
            bu_entity,
            entity_ix,
            bu_ix,
            accounts,
            versions,
            version_ix,
            facts,
            sources: d.amounts,
            drivers,
            driver_ix,
            driver_agg,
            settings: d.settings,
            rates,
        }
    }

    /// Number of interned facts (tests, diagnostics).
    pub fn fact_count(&self) -> usize {
        self.facts.len()
    }

    /// Facts of a version within `[from, to]` (binary search on the sort).
    /// Returns the index of the first one and the slice.
    pub(crate) fn slice(&self, version: u16, from: i32, to: i32) -> (usize, &[PFact]) {
        let start = self
            .facts
            .partition_point(|f| (f.version, f.period) < (version, from));
        let end = self
            .facts
            .partition_point(|f| (f.version, f.period) <= (version, to));
        (start, self.facts.get(start..end.max(start)).unwrap_or(&[]))
    }

    pub(crate) fn account_line(&self, account: u32) -> &str {
        self.accounts
            .get(account as usize)
            .map_or("", |a| a.code.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periods_round_trip() {
        let n = parse_period("2026-09").unwrap();
        assert_eq!(format_period(n), "2026-09");
        assert_eq!(parse_period("2027-01").unwrap() - n, 4);
        assert!(parse_period("2026-13").is_none() && parse_period("26-01").is_none());
    }
}
