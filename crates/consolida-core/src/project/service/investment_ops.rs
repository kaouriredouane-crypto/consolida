//! Investment budget (v1.7.1): the planned acquisitions of a budget
//! version (`investment` in the catalog, key `version|entity|code`), their
//! payments and the depreciation they add.
//!
//! - The planned depreciation of the fiscal year is the one of the
//!   register (assets already held) plus the one of the projects, month by
//!   month, on the expense accounts 6191 to 6193.
//! - Publishing writes it to the version as one batch on the « Non
//!   réparti » BU of the entity (one fact per asset or project and month,
//!   traceable to its code), which replaces the previous publication. The
//!   global budget then shows it locked, like any other import.
//! - The cash plan pays the projects with their VAT (see `treasury_plan_ops`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::global_budget_ops::fiscal_months;
use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::assets::investment::{monthly_dotations, payments, Cash, Investment};
use crate::assets::{self, Asset};
use crate::balance::chart;
use crate::project::data::{BatchSummary, ImportBatch, NewFact};
use crate::project::time::iso8601;
use crate::security::permissions::{allowed, Permission, Target};
use crate::treasury::DEFAULT_VAT_BPS;

pub(crate) const INVESTMENTS: &str = "investment";
/// Marker of the batches written by the publication (`ImportBatch.sheet`).
pub const INVESTMENT_SHEET: &str = "IMMOBILISATIONS-BUDGET";

pub(crate) fn investment_key(version: &str, entity: &str, code: &str) -> String {
    format!("{version}|{entity}|{code}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct InvestmentsRequest {
    pub version: String,
    pub entity: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct InvestmentKey {
    pub version: String,
    pub entity: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct InvestmentSaveRequest {
    pub investment: Investment,
    /// Code before an edit (renaming); `None` for a new project.
    pub previous_code: Option<String>,
}

/// One project with its payments and its depreciation of the year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct InvestmentRow {
    pub investment: Investment,
    /// VAT rate used (the project's, else the entity's), basis points.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vat_bps: i64,
    pub payments: Vec<Cash>,
    /// Depreciation over the fiscal year of the version.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub dotation: i64,
    pub dotation_account: Option<String>,
}

/// One depreciation expense account, month by month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct InvestmentDotation {
    /// `6191`, `6192`, `6193`.
    pub account: String,
    pub label_fr: String,
    pub label_en: String,
    /// Assets already in the register.
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub register: Vec<i64>,
    /// Planned projects.
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub projects: Vec<i64>,
    /// Published in the version.
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub published: Vec<i64>,
    /// Same account in the other batches of the version (counted twice
    /// once published).
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub other: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct InvestmentsView {
    pub version: String,
    pub entity: String,
    pub can_edit: bool,
    pub locked: bool,
    /// BU that receives the publication.
    pub bu: String,
    /// Months of the fiscal year of the version for this entity.
    pub months: Vec<String>,
    /// VAT rate of the entity, basis points.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub entity_vat_bps: i64,
    pub projects: Vec<InvestmentRow>,
    pub dotations: Vec<InvestmentDotation>,
    pub published_at: Option<String>,
    pub published_by: Option<String>,
    /// The computed depreciation differs from the one published.
    pub stale: bool,
}

/// A depreciation source written to the version: code, label, account
/// and amount of each month.
struct Source {
    code: String,
    label: String,
    account: &'static str,
    months: Vec<i64>,
}

impl ProjectService {
    /// Every planned investment.
    pub(crate) fn planned(&self) -> ServiceResult<Vec<Investment>> {
        let mut out: Vec<Investment> = self
            .repo
            .catalog(INVESTMENTS)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<Investment>(j).ok())
            .collect();
        out.sort_by(|a, b| {
            (&a.version, &a.entity, &a.in_service, &a.code).cmp(&(
                &b.version,
                &b.entity,
                &b.in_service,
                &b.code,
            ))
        });
        Ok(out)
    }

    pub(crate) fn put_investment(&mut self, i: &Investment) -> ServiceResult<()> {
        let json = serde_json::to_string(i).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(
                INVESTMENTS,
                &investment_key(&i.version, &i.entity, &i.code),
                0,
                &json,
            )
            .map_err(store)
    }

    /// VAT rate of an entity (treasury setting), basis points.
    pub(crate) fn entity_vat(&self, entity: &str) -> ServiceResult<i64> {
        Ok(i64::from(
            self.vat_rates()?
                .get(entity)
                .copied()
                .unwrap_or(DEFAULT_VAT_BPS as i32),
        ))
    }

    /// Depreciation sources of an entity over `months`: the register, then
    /// the projects of the version.
    fn dotation_sources(
        &self,
        version: &str,
        entity: &str,
        start: u32,
        months: &[String],
    ) -> ServiceResult<(Vec<Source>, Vec<Source>)> {
        let source = |a: &Asset| -> Option<Source> {
            let account = assets::dotation_account(&a.account)?;
            let values = monthly_dotations(a, start, months);
            values.iter().any(|v| *v != 0).then(|| Source {
                code: a.code.clone(),
                label: a.label.clone(),
                account,
                months: values,
            })
        };
        let register = self
            .register()?
            .iter()
            .filter(|a| a.entity == entity)
            .filter_map(source)
            .collect();
        let projects = self
            .planned()?
            .iter()
            .filter(|i| i.version == version && i.entity == entity)
            .filter_map(|i| source(&i.as_asset()))
            .collect();
        Ok((register, projects))
    }

    /// Batches of the publication of a version and entity (active).
    fn published_batches(&self, version: &str, entity: &str) -> ServiceResult<Vec<ImportBatch>> {
        Ok(self
            .repo
            .batches()
            .map_err(store)?
            .into_iter()
            .filter(|b| {
                b.sheet == INVESTMENT_SHEET
                    && b.status == "ACTIVE"
                    && b.summary.versions == [version.to_owned()]
                    && b.summary.entities == [entity.to_owned()]
            })
            .collect())
    }

    /// Projects, depreciation computed and published.
    pub fn investments(&mut self, req: InvestmentsRequest, now_ms: i64) -> ServiceResult<InvestmentsView> {
        let user = self.require(now_ms, Permission::ViewDashboards, Target::Entity(&req.entity))?;
        let (version, _) = self.budget_version(&req.version)?;
        let start = self.entity_start(&req.entity)?;
        let months = fiscal_months(version.fiscal_year, start);
        let entity_vat = self.entity_vat(&req.entity)?;
        let (register, projects) = self.dotation_sources(&version.code, &req.entity, start, &months)?;

        let rows: Vec<InvestmentRow> = self
            .planned()?
            .into_iter()
            .filter(|i| i.version == version.code && i.entity == req.entity)
            .map(|i| {
                let vat_bps = i.vat_bps.unwrap_or(entity_vat);
                let dotation = monthly_dotations(&i.as_asset(), start, &months).iter().sum();
                InvestmentRow {
                    vat_bps,
                    payments: payments(&i, vat_bps),
                    dotation,
                    dotation_account: assets::dotation_account(&i.account).map(str::to_owned),
                    investment: i,
                }
            })
            .collect();

        // Facts of the version on the depreciation accounts.
        let published_ids: Vec<i64> = self
            .published_batches(&version.code, &req.entity)?
            .iter()
            .map(|b| b.id)
            .collect();
        let index: BTreeMap<&str, usize> = months.iter().enumerate().map(|(i, m)| (m.as_str(), i)).collect();
        let mut grids: BTreeMap<&'static str, InvestmentDotation> = BTreeMap::new();
        let line = |grids: &mut BTreeMap<&'static str, InvestmentDotation>, account: &'static str| {
            let (fr, en) = chart::closest(account).unwrap_or(("", ""));
            grids.entry(account).or_insert_with(|| InvestmentDotation {
                account: account.to_owned(),
                label_fr: fr.to_owned(),
                label_en: en.to_owned(),
                register: vec![0; months.len()],
                projects: vec![0; months.len()],
                published: vec![0; months.len()],
                other: vec![0; months.len()],
            });
        };
        for (sources, projects) in [(&register, false), (&projects, true)] {
            for s in sources {
                line(&mut grids, s.account);
                if let Some(g) = grids.get_mut(s.account) {
                    let target = if projects {
                        &mut g.projects
                    } else {
                        &mut g.register
                    };
                    for (t, v) in target.iter_mut().zip(&s.months) {
                        *t += v;
                    }
                }
            }
        }
        for f in self.repo.active_facts("AMOUNTS", &version.code).map_err(store)? {
            if f.data.entity != req.entity {
                continue;
            }
            let (Some(code), Some(&i)) = (f.data.account.as_deref(), index.get(f.data.period.as_str()))
            else {
                continue;
            };
            let Some(account) = ["6191", "6192", "6193"].into_iter().find(|a| code.starts_with(a)) else {
                continue;
            };
            line(&mut grids, account);
            if let Some(g) = grids.get_mut(account) {
                let target = if published_ids.contains(&f.batch) {
                    &mut g.published
                } else {
                    &mut g.other
                };
                target[i] += f.data.cents;
            }
        }
        let dotations: Vec<InvestmentDotation> = grids.into_values().collect();
        let stale = dotations.iter().any(|d| {
            d.register
                .iter()
                .zip(&d.projects)
                .zip(&d.published)
                .any(|((r, p), x)| r + p != *x)
        });
        let last = self
            .published_batches(&version.code, &req.entity)?
            .into_iter()
            .max_by_key(|b| b.id);
        let can_edit = !version.locked
            && allowed(
                user.role,
                &user.scope,
                Permission::EditData,
                Target::Entity(&req.entity),
            );
        Ok(InvestmentsView {
            version: version.code.clone(),
            entity: req.entity.clone(),
            can_edit,
            locked: version.locked,
            bu: crate::import::unallocated_bu(&req.entity),
            months,
            entity_vat_bps: entity_vat,
            projects: rows,
            dotations,
            published_at: last.as_ref().map(|b| b.created_at.clone()),
            published_by: last.map(|b| b.created_by),
            stale,
        })
    }

    /// Checks that the version takes investments and is open for writing.
    fn writable_version(
        &mut self,
        code: &str,
        now_ms: i64,
    ) -> ServiceResult<crate::project::settings::Version> {
        let (version, _) = self.budget_version(code)?;
        if version.locked {
            let _ = self.audit(
                now_ms,
                "DENIED_LOCKED",
                "version",
                &version.code,
                None::<&()>,
                None::<&()>,
            );
            return Err(err("INVALID_INPUT", "import.errors.locked"));
        }
        Ok(version)
    }

    /// Creates or changes a planned investment.
    pub fn investment_save(&mut self, req: InvestmentSaveRequest, now_ms: i64) -> ServiceResult<()> {
        let mut i = req.investment;
        i.entity = i.entity.trim().to_ascii_uppercase();
        i.code = i.code.trim().to_owned();
        i.label = i.label.trim().to_owned();
        i.account = i.account.trim().to_owned();
        self.require(now_ms, Permission::EditData, Target::Entity(&i.entity))?;
        self.writable_version(&i.version, now_ms)?;
        self.entity_start(&i.entity)?;
        i.validate().map_err(|k| err("INVALID_INPUT", k))?;
        let planned = self.planned()?;
        let same =
            |x: &Investment, code: &str| x.version == i.version && x.entity == i.entity && x.code == code;
        let previous = req.previous_code.as_deref().map(str::trim);
        let before = previous.and_then(|p| planned.iter().find(|x| same(x, p)).cloned());
        if previous.is_some() && before.is_none() {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        let renamed = previous.is_some_and(|p| p != i.code);
        if (previous.is_none() || renamed) && planned.iter().any(|x| same(x, &i.code)) {
            return Err(err("CONFLICT", "investments.errors.duplicate"));
        }
        if let (true, Some(p)) = (renamed, previous) {
            self.repo
                .delete_catalog(INVESTMENTS, &investment_key(&i.version, &i.entity, p))
                .map_err(store)?;
        }
        self.put_investment(&i)?;
        self.audit(
            now_ms,
            "INVESTMENT",
            "investment",
            &investment_key(&i.version, &i.entity, &i.code),
            before.as_ref(),
            Some(&i),
        )
    }

    /// Removes a planned investment.
    pub fn investment_delete(&mut self, req: InvestmentKey, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        self.writable_version(&req.version, now_ms)?;
        let key = investment_key(&req.version, &req.entity, &req.code);
        let before = self
            .planned()?
            .into_iter()
            .find(|i| i.version == req.version && i.entity == req.entity && i.code == req.code)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        self.repo.delete_catalog(INVESTMENTS, &key).map_err(store)?;
        self.audit(
            now_ms,
            "INVESTMENT_DELETE",
            "investment",
            &key,
            Some(&before),
            None::<&()>,
        )
    }

    /// Writes the planned depreciation (register + projects) to the
    /// version, replacing the previous publication.
    pub fn investment_publish(
        &mut self,
        req: InvestmentsRequest,
        now_ms: i64,
    ) -> ServiceResult<InvestmentsView> {
        let user = self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let version = self.writable_version(&req.version, now_ms)?;
        let start = self.entity_start(&req.entity)?;
        let months = fiscal_months(version.fiscal_year, start);
        let (register, projects) = self.dotation_sources(&version.code, &req.entity, start, &months)?;
        let bu = self.ensure_unallocated_bu(&req.entity, now_ms)?;
        let mut facts = Vec::new();
        for (kind, sources) in [("REGISTRE", &register), ("PROJET", &projects)] {
            for s in sources {
                for (cents, period) in s.months.iter().zip(&months).filter(|(c, _)| **c != 0) {
                    facts.push(NewFact {
                        version: version.code.clone(),
                        entity: req.entity.clone(),
                        bu: bu.clone(),
                        account: Some(s.account.to_owned()),
                        period: period.clone(),
                        cents: *cents,
                        partner: None,
                        source_code: s.code.clone(),
                        source_label: format!("{kind} {}", s.label).chars().take(200).collect(),
                        row: u32::try_from(facts.len() + 1).unwrap_or(u32::MAX),
                    });
                }
            }
        }
        let mut supersede = Vec::new();
        for b in self.published_batches(&version.code, &req.entity)? {
            supersede.extend(
                self.repo
                    .batch_facts(b.id, 0)
                    .map_err(store)?
                    .into_iter()
                    .filter(|f| f.superseded_by.is_none())
                    .map(|f| f.id),
            );
        }
        if facts.is_empty() && supersede.is_empty() {
            return Err(err("INVALID_INPUT", "investments.errors.nothing"));
        }
        let mut periods: Vec<String> = facts.iter().map(|f| f.period.clone()).collect();
        periods.sort();
        periods.dedup();
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let total: i64 = facts.iter().map(|f| f.cents).sum();
        let batch = ImportBatch {
            id: 0,
            kind: "AMOUNTS".into(),
            file_name: "Budget d'investissements".into(),
            file_sha256: String::new(),
            sheet: INVESTMENT_SHEET.into(),
            mode: "REPLACE".into(),
            rows_read: count(register.len() + projects.len()),
            facts: count(facts.len()),
            status: "ACTIVE".into(),
            created_at: iso8601(now_ms),
            created_by: user.login.clone(),
            cancelled_at: None,
            cancelled_by: None,
            summary: BatchSummary {
                versions: vec![version.code.clone()],
                entities: vec![req.entity.clone()],
                bus: vec![bu],
                periods,
                total_cents: total,
                replaced: count(supersede.len()),
                to_classify: 0,
            },
        };
        self.repo
            .insert_import(&batch, &facts, &supersede)
            .map_err(store)?;
        self.audit(
            now_ms,
            "INVESTMENT_PUBLISH",
            "investment",
            &format!("{}|{}", version.code, req.entity),
            None::<&()>,
            Some(&(register.len(), projects.len(), facts.len(), total)),
        )?;
        self.investments(req, now_ms)
    }
}
