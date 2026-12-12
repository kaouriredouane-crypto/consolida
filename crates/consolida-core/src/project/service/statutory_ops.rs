//! Statutory consolidation CGNC (v1.9.0): the register of the holding
//! links (catalog `participation`, key `holder|subsidiary`) and the
//! consolidated statements N / N-1 with the perimeter, the consolidation
//! journal and the check of the cost of the shares.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::balance_ops::{BalanceEntity, BalanceWarning, Gathered};
use super::settings_ops::err_internal;
use super::statements_ops::{balance_req, lines, merge, StatementLine, StatementsRequest};
use super::{err, store, ProjectService, ServiceResult};
use crate::balance::{side_of, BalanceSide, Entry};
use crate::project::workflow::fiscal_range;
use crate::security::permissions::{access, allowed, Access, Permission, Target};
use crate::statements::{self, Item, Row, Statements};
use crate::statutory::{self, JournalLine, Link, Outcome, PerimeterRow, SharesCheck};

const PARTICIPATIONS: &str = "participation";
/// Journal lines returned to the screen.
pub const MAX_JOURNAL: usize = 2_000;

fn key(holder: &str, subsidiary: &str) -> String {
    format!("{holder}|{subsidiary}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ParticipationSaveRequest {
    /// Link replaced (holder, subsidiary), when edited; `None`: a new one.
    pub previous: Option<ParticipationKey>,
    pub link: Link,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ParticipationKey {
    pub holder: String,
    pub subsidiary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatutoryView {
    pub version: String,
    pub period: Option<String>,
    pub periods: Vec<String>,
    pub currency: String,
    pub compare: Option<String>,
    pub compare_sheet_period: Option<String>,
    pub compare_income_period: Option<String>,
    pub assets: Vec<StatementLine>,
    pub liabilities: Vec<StatementLine>,
    pub income: Vec<StatementLine>,
    pub perimeter: Vec<PerimeterRow>,
    pub journal: Vec<JournalLine>,
    pub journal_total: u32,
    pub shares: Vec<SharesCheck>,
    /// The whole register.
    pub links: Vec<Link>,
    /// Entities of the project (code, name) for the register editor.
    pub entities: Vec<BalanceEntity>,
    pub can_edit: bool,
    pub warnings: Vec<BalanceWarning>,
}

fn items(o: &Outcome) -> Vec<Item> {
    o.balance
        .lines
        .iter()
        .map(|((kind, code), l)| Item {
            kind: *kind,
            code: code.clone(),
            cents: l.consolidated(),
        })
        .collect()
}

/// Result lines of the months before the acquisition of each subsidiary
/// whose first link was acquired during the fiscal year (owner's review of
/// 11/12/2026: the month of the acquisition counts as earned by the group).
pub(super) fn pre_acquisition(g: &Gathered, links: &[Link], fiscal_start: &str) -> Vec<Entry> {
    let mut first: BTreeMap<&str, &str> = BTreeMap::new();
    for l in links {
        let month = l.acquired.get(0..7).unwrap_or_default();
        let e = first.entry(l.subsidiary.as_str()).or_insert(month);
        if month < *e {
            *e = month;
        }
    }
    g.entries
        .iter()
        .zip(&g.sources)
        .filter(|(e, s)| {
            first.get(e.entity.as_str()).is_some_and(|acq| {
                *acq > fiscal_start
                    && s.period.as_str() >= fiscal_start
                    && s.period.as_str() < *acq
                    && (e.code.is_empty() || side_of(&e.code) == BalanceSide::Result)
            })
        })
        .map(|(e, _)| e.clone())
        .collect()
}

fn warn(into: &mut Vec<BalanceWarning>, key: &str, value: String) {
    let w = BalanceWarning {
        key: key.into(),
        value,
    };
    if !into.contains(&w) {
        into.push(w);
    }
}

impl ProjectService {
    pub(crate) fn participations(&self) -> ServiceResult<Vec<Link>> {
        let mut out: Vec<Link> = self
            .repo
            .catalog(PARTICIPATIONS)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<Link>(j).ok())
            .collect();
        out.sort_by(|a, b| (&a.holder, &a.subsidiary).cmp(&(&b.holder, &b.subsidiary)));
        Ok(out)
    }

    pub(crate) fn put_participation(&mut self, l: &Link) -> ServiceResult<()> {
        let json = serde_json::to_string(l).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(PARTICIPATIONS, &key(&l.holder, &l.subsidiary), 0, &json)
            .map_err(store)
    }

    fn entity_codes(&self) -> ServiceResult<Vec<String>> {
        Ok(self
            .repo
            .entities()
            .map_err(store)?
            .into_iter()
            .map(|e| e.code)
            .collect())
    }

    /// Adds or replaces a link of the register (journaled).
    pub fn participation_save(&mut self, req: ParticipationSaveRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let mut link = req.link;
        link.holder = link.holder.trim().to_ascii_uppercase();
        link.subsidiary = link.subsidiary.trim().to_ascii_uppercase();
        let mut register = self.participations()?;
        let previous = req
            .previous
            .as_ref()
            .and_then(|k| {
                register
                    .iter()
                    .position(|l| l.holder == k.holder && l.subsidiary == k.subsidiary)
            })
            .map(|i| register.remove(i));
        if req.previous.is_none()
            && register
                .iter()
                .any(|l| l.holder == link.holder && l.subsidiary == link.subsidiary)
        {
            return Err(err("INVALID_INPUT", "statutory.errors.duplicate"));
        }
        let before = register
            .iter()
            .position(|l| l.holder == link.holder && l.subsidiary == link.subsidiary)
            .map(|i| register.remove(i))
            .or(previous.clone());
        register.push(link.clone());
        statutory::validate(&self.entity_codes()?, &register).map_err(|e| err("INVALID_INPUT", e.key()))?;
        if let Some(p) = &previous {
            self.repo
                .delete_catalog(PARTICIPATIONS, &key(&p.holder, &p.subsidiary))
                .map_err(store)?;
        }
        self.put_participation(&link)?;
        self.audit(
            now_ms,
            "PARTICIPATION_SAVE",
            PARTICIPATIONS,
            &key(&link.holder, &link.subsidiary),
            before.as_ref(),
            Some(&link),
        )
    }

    pub fn participation_delete(&mut self, req: ParticipationKey, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let k = key(&req.holder, &req.subsidiary);
        let before = self
            .participations()?
            .into_iter()
            .find(|l| l.holder == req.holder && l.subsidiary == req.subsidiary)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        self.repo.delete_catalog(PARTICIPATIONS, &k).map_err(store)?;
        self.audit(
            now_ms,
            "PARTICIPATION_DELETE",
            PARTICIPATIONS,
            &k,
            Some(&before),
            None::<&Link>,
        )
    }

    /// Statutory consolidation of a gathered balance.
    fn statutory_of(&self, g: &Gathered, register: &[Link], fiscal_start: &str) -> ServiceResult<Outcome> {
        let codes: Vec<String> = g.entities.iter().map(|e| e.code.clone()).collect();
        let links: Vec<Link> = register
            .iter()
            .filter(|l| codes.contains(&l.holder) && codes.contains(&l.subsidiary))
            .cloned()
            .collect();
        let closing = g.period.clone().unwrap_or_else(|| fiscal_start.to_owned());
        let before = pre_acquisition(g, &links, fiscal_start);
        statutory::consolidate(&statutory::Input {
            entities: &codes,
            entries: &g.entries,
            translation: &g.translation,
            pre_acquisition: &before,
            links: &links,
            closing: &closing,
            fiscal_start,
        })
        .map_err(|e| err("INVALID_INPUT", e.key()))
    }

    /// First month of the fiscal year `year` of the scope.
    pub(super) fn fiscal_start_of(&self, g: &Gathered, year: i32) -> ServiceResult<String> {
        let start = self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .find(|e| g.entities.iter().any(|x| x.code == e.code))
            .map_or(1, |e| e.fy_start_month);
        Ok(fiscal_range(year, start).0)
    }

    /// The statutory consolidated statements of a version, with N-1.
    pub fn statutory(&mut self, req: StatementsRequest, now_ms: i64) -> ServiceResult<StatutoryView> {
        let user = self.guard(now_ms, false)?;
        if access(user.role, Permission::ViewDashboards) != Access::All {
            return Err(err("FORBIDDEN", "statutory.errors.groupOnly"));
        }
        let can_edit = allowed(
            user.role,
            &user.scope,
            Permission::ManageStructure,
            Target::Global,
        );
        let settings = self.load_settings()?;
        let year_of = |code: &str| {
            settings
                .versions
                .iter()
                .find(|v| v.code == code)
                .map(|v| v.fiscal_year)
        };
        let plan = self.plan(&req, now_ms)?;
        let register = self.participations()?;
        let year = year_of(&req.version).unwrap_or_default();
        let start = self.fiscal_start_of(&plan.current, year)?;
        let now = self.statutory_of(&plan.current, &register, &start)?;
        let st_now = statements::build_with(&items(&now), true);
        let mut warnings = plan.current.warnings.clone();
        let (mut sheet, mut income): (Option<Statements>, Option<Statements>) = (None, None);
        if let Some(c) = &plan.compare {
            let c_start = self.fiscal_start_of(&plan.current, c.fiscal_year)?;
            let s = self.gather(&balance_req(&c.code, plan.sheet_period.clone()), now_ms)?;
            let i = self.gather(&balance_req(&c.code, plan.income_period.clone()), now_ms)?;
            merge(&mut warnings, s.warnings.clone());
            merge(&mut warnings, i.warnings.clone());
            sheet = Some(statements::build_with(
                &items(&self.statutory_of(&s, &register, &c_start)?),
                true,
            ));
            income = Some(statements::build_with(
                &items(&self.statutory_of(&i, &register, &c_start)?),
                true,
            ));
        } else {
            warn(&mut warnings, "noComparative", req.version.clone());
        }
        if register.is_empty() {
            warn(&mut warnings, "noRegister", String::new());
        }
        for r in now
            .perimeter
            .iter()
            .filter(|r| r.note == Some(statutory::PerimeterNote::AcquiredInYear))
        {
            warn(&mut warnings, "acquiredInYear", r.entity.clone());
        }
        for s in now.shares.iter().filter(|s| s.gap_cents != 0) {
            warn(&mut warnings, "sharesGap", s.holder.clone());
        }
        let total = |rows: &[Row], key: &str| rows.iter().find(|r| r.key == key).map_or(0, Row::net);
        if total(&st_now.assets, "totalAssets") != total(&st_now.liabilities, "totalLiabilities") {
            warn(&mut warnings, "sheetUnbalanced", req.version.clone());
        }
        let names = self.repo.entities().map_err(store)?;
        let entities = names
            .iter()
            .map(|e| BalanceEntity {
                code: e.code.clone(),
                name: e.name.clone(),
                currency: e.currency.clone(),
                positions_period: None,
            })
            .collect();
        let journal_total = u32::try_from(now.journal.len()).unwrap_or(u32::MAX);
        let mut journal = now.journal;
        journal.truncate(MAX_JOURNAL);
        Ok(StatutoryView {
            version: req.version.clone(),
            period: plan.current.period.clone(),
            periods: plan.current.periods.clone(),
            currency: plan.current.currency.clone(),
            compare: plan.compare.as_ref().map(|c| c.code.clone()),
            compare_sheet_period: plan.sheet_period,
            compare_income_period: plan.income_period,
            assets: lines(&st_now.assets, sheet.as_ref().map(|s| s.assets.as_slice())),
            liabilities: lines(
                &st_now.liabilities,
                sheet.as_ref().map(|s| s.liabilities.as_slice()),
            ),
            income: lines(&st_now.income, income.as_ref().map(|s| s.income.as_slice())),
            perimeter: now.perimeter,
            journal,
            journal_total,
            shares: now.shares,
            links: register,
            entities,
            can_edit,
            warnings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::service::balance_ops::BalanceSource;

    fn line(entity: &str, code: &str, period: &str, cents: i64) -> (Entry, BalanceSource) {
        (
            Entry {
                entity: entity.into(),
                code: code.into(),
                partner: None,
                cents,
            },
            BalanceSource {
                batch: 1,
                row: 1,
                entity: entity.into(),
                period: period.into(),
                source_code: code.into(),
                source_label: String::new(),
                partner: None,
                original_cents: cents,
                cents,
            },
        )
    }

    #[test]
    fn the_months_before_an_acquisition_of_the_year_are_set_apart() {
        let (entries, sources): (Vec<_>, Vec<_>) = [
            line("B", "7111", "2027-01", -10),
            line("B", "7111", "2027-03", -20),
            line("B", "6111", "2027-02", 5),
            line("B", "7111", "2027-04", -40),
            line("B", "5141", "2027-02", 99),
            line("A", "7111", "2027-01", -7),
        ]
        .into_iter()
        .unzip();
        let g = Gathered {
            period: Some("2027-06".into()),
            periods: Vec::new(),
            currency: "MAD".into(),
            entities: Vec::new(),
            entries,
            sources,
            translation: BTreeMap::new(),
            warnings: Vec::new(),
        };
        let link = |sub: &str, acquired: &str| Link {
            holder: "HO".into(),
            subsidiary: sub.into(),
            interest_bps: 10_000,
            control_bps: 10_000,
            joint: false,
            acquired: acquired.into(),
            cost_cents: 0,
            equity_cents: 0,
            goodwill_years: 0,
        };
        let before = pre_acquisition(&g, &[link("B", "2027-04-15"), link("A", "2026-05-01")], "2027-01");
        let cents: Vec<i64> = before.iter().map(|e| e.cents).collect();
        assert_eq!(cents, vec![-10, -20, 5]);
        assert!(pre_acquisition(&g, &[link("B", "2027-01-01")], "2027-01").is_empty());
    }
}
