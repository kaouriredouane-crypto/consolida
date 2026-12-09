//! Cash plan (v1.6.1): the net cash at the last closing of an actual
//! version, carried forward month by month (12 rolling months or to the
//! end of the fiscal year) or week by week (13 weeks) with the receipts
//! and payments of the forecast (landing, else budget) and the flows
//! entered by hand. Delays by entity (`treasury_delay`) and entered flows
//! (`treasury_flow`) are kept in the catalog.

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use super::balance_ops::{BalanceWarning, Gathered};
use super::settings_ops::err_internal;
use super::statements_ops::{balance_req, consolidated};
use super::treasury_ops::entity_lines;
use super::{err, store, ProjectService, ServiceResult, Target};
use crate::assets::investment::payments;
use crate::project::settings::Version;
use crate::project::workflow::fiscal_range;
use crate::security::permissions::{allowed, Permission};
use crate::statements;
use crate::treasury::plan::{self, EntityInput, Manual, MonthFlows, Plan};
use crate::treasury::{self, with_vat, DEFAULT_VAT_BPS};

const DELAYS: &str = "treasury_delay";
const FLOWS: &str = "treasury_flow";
/// Kinds of version a plan reads its flows from, in order of preference.
const SOURCES: [&str; 3] = ["ATTERRISSAGE", "BUDGET_REVISE", "BUDGET_INITIAL"];
/// Months computed for a plan of 13 weeks (91 days).
const WEEK_MONTHS: usize = 4;
const WEEKS: usize = 13;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum PlanHorizon {
    /// The 12 months after the closing.
    Months12,
    /// The months left in the fiscal year.
    FiscalYear,
    /// 13 weeks after the closing.
    Weeks13,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryPlanRequest {
    /// Actual version giving the opening cash.
    pub version: String,
    /// Closing month; `None`: the last month with a balance sheet.
    pub period: Option<String>,
    /// Version of the forecast for the closing's fiscal year; `None`: the
    /// landing, else the revised, else the initial budget.
    pub source: Option<String>,
    pub horizon: PlanHorizon,
    /// One entity (its own flows), or the group (intragroup flows left out).
    pub entity: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum DelayMode {
    /// The DSO and DPO of the entity at the closing.
    Actual,
    /// Delays entered by hand.
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DelaySetting {
    pub mode: DelayMode,
    /// Tenths of a day, used in `MANUAL` mode.
    pub dso: i32,
    pub dpo: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryDelayRequest {
    pub entity: String,
    pub setting: DelaySetting,
}

/// One flow entered by hand: amount of a category in a month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlanFlow {
    /// `investments`, `disposals`, `loansIn`, `loansOut`, `dividendsIn`,
    /// `dividendsOut`, `equityIn`, `partnerAccounts`, `corporateTax`,
    /// `vatAdjustment`.
    pub category: String,
    pub period: String,
    /// As entered: positive, except partner accounts and VAT adjustments
    /// (+ received, − paid). Zero removes the flow.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryFlowsRequest {
    pub entity: String,
    pub flows: Vec<PlanFlow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlanColumn {
    /// `AAAA-MM`, or the first day of the week.
    pub key: String,
    /// First and last day (weeks); `None` for months.
    pub start: Option<String>,
    pub end: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlanLine {
    /// i18n key under `treasuryPlan.lines`.
    pub key: String,
    /// Cash effect of each column: + received, − paid; closing cash for
    /// `closingCash`.
    #[cfg_attr(feature = "ts", ts(type = "number[]"))]
    pub values: Vec<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
    /// Entered by hand (else computed from the forecast and the balance).
    pub manual: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlanEntity {
    pub entity: String,
    pub name: String,
    pub vat_bps: i32,
    pub setting: DelaySetting,
    /// Delays used by the plan and the entity's actual ones (tenths).
    pub dso: i32,
    pub dpo: i32,
    pub actual_dso: Option<i32>,
    pub actual_dpo: Option<i32>,
    pub can_edit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryPlanView {
    pub version: String,
    /// Closing month of the opening cash.
    pub period: Option<String>,
    /// Closing months with a balance sheet, for the picker.
    pub periods: Vec<String>,
    pub currency: String,
    pub horizon: PlanHorizon,
    pub entity: Option<String>,
    /// Versions a forecast can be read from, and those read.
    pub sources: Vec<String>,
    pub sources_used: Vec<String>,
    pub columns: Vec<PlanColumn>,
    /// Months of the plan (where flows are entered).
    pub months: Vec<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub opening_cash: i64,
    pub lines: Vec<PlanLine>,
    /// Lowest closing cash and its column.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub lowest_cash: Option<i64>,
    pub lowest_column: Option<String>,
    pub negative_columns: u32,
    pub entities: Vec<PlanEntity>,
    /// Flows entered for the selected entity.
    pub flows: Vec<PlanFlow>,
    pub warnings: Vec<BalanceWarning>,
}

fn flow_key(entity: &str, category: &str, period: &str) -> String {
    format!("{entity}|{category}|{period}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredFlow {
    entity: String,
    #[serde(flatten)]
    flow: PlanFlow,
}

/// Monthly operating flows of each entity, from the gathered forecast.
fn monthly_flows(
    g: &Gathered,
    months: &[String],
    group: bool,
    entities: &BTreeSet<String>,
) -> HashMap<String, Vec<MonthFlows>> {
    let mut out: HashMap<String, Vec<MonthFlows>> = HashMap::new();
    for (e, s) in g.entries.iter().zip(&g.sources) {
        let Some(i) = months.iter().position(|m| *m == s.period) else {
            continue;
        };
        if group && e.partner.as_ref().is_some_and(|p| entities.contains(p)) {
            continue;
        }
        let v = out
            .entry(e.entity.clone())
            .or_insert_with(|| vec![MonthFlows::default(); months.len()]);
        v[i].add(&e.code, e.cents);
    }
    out
}

fn to_tenths(v: Option<i64>) -> Option<i32> {
    v.and_then(|x| i32::try_from(x).ok())
}

impl ProjectService {
    fn delay_settings(&self) -> ServiceResult<HashMap<String, DelaySetting>> {
        let mut out = HashMap::new();
        for json in self.repo.catalog(DELAYS).map_err(store)? {
            if let Ok((entity, s)) = serde_json::from_str::<(String, DelaySetting)>(&json) {
                out.insert(entity, s);
            }
        }
        Ok(out)
    }

    fn stored_flows(&self) -> ServiceResult<Vec<StoredFlow>> {
        Ok(self
            .repo
            .catalog(FLOWS)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<StoredFlow>(j).ok())
            .collect())
    }

    /// The forecast version of a fiscal year: the one picked, else the
    /// first of [`SOURCES`] that holds amounts.
    fn source_of(
        &self,
        versions: &[Version],
        fiscal_year: i32,
        picked: Option<&str>,
    ) -> ServiceResult<Option<Version>> {
        if let Some(v) = picked.and_then(|c| {
            versions
                .iter()
                .find(|v| v.code == c && v.fiscal_year == fiscal_year)
        }) {
            return Ok(Some(v.clone()));
        }
        for kind in SOURCES {
            for v in versions
                .iter()
                .filter(|v| v.kind == kind && v.fiscal_year == fiscal_year)
            {
                if !self
                    .repo
                    .active_facts("AMOUNTS", &v.code)
                    .map_err(store)?
                    .is_empty()
                {
                    return Ok(Some(v.clone()));
                }
            }
        }
        Ok(None)
    }

    /// The cash plan of a scope.
    pub fn treasury_plan(
        &mut self,
        req: TreasuryPlanRequest,
        now_ms: i64,
    ) -> ServiceResult<TreasuryPlanView> {
        let user = self.guard(now_ms, false)?;
        let settings = self.load_settings()?;
        let version = settings
            .versions
            .iter()
            .find(|v| v.code == req.version)
            .cloned()
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let g = self.gather(&balance_req(&req.version, req.period.clone()), now_ms)?;
        let mut warnings = g.warnings.clone();
        let rates = self.vat_rates()?;
        let all = self.repo.entities().map_err(store)?;
        let starts: HashMap<String, String> = all
            .iter()
            .map(|e| {
                (
                    e.code.clone(),
                    fiscal_range(version.fiscal_year, e.fy_start_month).0,
                )
            })
            .collect();
        let group_start = g.entities.first().and_then(|e| starts.get(&e.code)).cloned();
        let (_, snaps) = self.treasury_at(&g, &rates, &starts, group_start.as_deref());
        let closing = g.period.clone().unwrap_or_default();
        let fy_end = g
            .entities
            .first()
            .and_then(|e| all.iter().find(|x| x.code == e.code))
            .map(|e| fiscal_range(version.fiscal_year, e.fy_start_month).1)
            .unwrap_or_default();
        let count = match req.horizon {
            PlanHorizon::Months12 => 12,
            PlanHorizon::Weeks13 => WEEK_MONTHS,
            PlanHorizon::FiscalYear => plan::months_after(&closing, 12)
                .iter()
                .take_while(|m| **m <= fy_end)
                .count(),
        };
        let months = plan::months_after(&closing, count);
        let scope: BTreeSet<String> = g.entities.iter().map(|e| e.code.clone()).collect();
        let group = req.entity.is_none();
        // Forecast flows, one version per fiscal year of the horizon.
        let mut flows: HashMap<String, Vec<MonthFlows>> = HashMap::new();
        let mut sources_used = Vec::new();
        // Months of the horizon covered by each forecast version.
        let mut covered: Vec<(String, Vec<String>)> = Vec::new();
        for (fy, picked) in [
            (version.fiscal_year, req.source.as_deref()),
            (version.fiscal_year + 1, None),
        ] {
            let current = fy == version.fiscal_year;
            let in_year: Vec<String> = months
                .iter()
                .map(|m| {
                    if (*m <= fy_end) == current {
                        m.clone()
                    } else {
                        String::new()
                    }
                })
                .collect();
            if in_year.iter().all(String::is_empty) {
                continue;
            }
            let Some(src) = self.source_of(&settings.versions, fy, picked)? else {
                warnings.push(BalanceWarning {
                    key: "noForecast".into(),
                    value: fy.to_string(),
                });
                continue;
            };
            let last = in_year.iter().filter(|m| !m.is_empty()).max().cloned();
            let gs = self.gather(&balance_req(&src.code, last), now_ms)?;
            for (entity, v) in monthly_flows(&gs, &in_year, group, &scope) {
                let slot = flows
                    .entry(entity)
                    .or_insert_with(|| vec![MonthFlows::default(); months.len()]);
                for (a, b) in slot.iter_mut().zip(v) {
                    a.sales += b.sales;
                    a.purchases += b.purchases;
                    a.staff += b.staff;
                    a.taxes += b.taxes;
                    a.other_payments += b.other_payments;
                    a.financial += b.financial;
                    a.other_receipts += b.other_receipts;
                }
            }
            sources_used.push(src.code.clone());
            covered.push((src.code.clone(), in_year));
        }
        // VAT of the closing month, from the actual version.
        let closing_months = vec![closing.clone()];
        let closing_flows = monthly_flows(&g, &closing_months, group, &scope);
        let delays = self.delay_settings()?;
        let stored = self.stored_flows()?;
        let planned = self.planned()?;
        let balance = consolidated(&g);
        let mut plans: Vec<Plan> = Vec::new();
        let mut entities = Vec::new();
        for (c, e) in g.entities.iter().enumerate() {
            let vat = i64::from(rates.get(&e.code).copied().unwrap_or(DEFAULT_VAT_BPS as i32));
            let own = entity_lines(&balance, c);
            let s = statements::build(&own);
            let x = treasury::inputs(&s, &own, &s);
            let snap = snaps.get(c).map(|(s, _)| s.kpis);
            let actual_dso = snap.and_then(|k| k.dso);
            let actual_dpo = snap.and_then(|k| k.dpo);
            let setting = delays.get(&e.code).copied().unwrap_or(DelaySetting {
                mode: DelayMode::Actual,
                dso: 0,
                dpo: 0,
            });
            let (dso, dpo) = match setting.mode {
                DelayMode::Manual => (i64::from(setting.dso), i64::from(setting.dpo)),
                DelayMode::Actual => {
                    if actual_dso.is_none() || actual_dpo.is_none() {
                        warnings.push(BalanceWarning {
                            key: "noActualDelay".into(),
                            value: e.code.clone(),
                        });
                    }
                    (actual_dso.unwrap_or(0).max(0), actual_dpo.unwrap_or(0).max(0))
                }
            };
            let last = closing_flows
                .get(&e.code)
                .and_then(|v| v.first())
                .copied()
                .unwrap_or_default();
            let closing_vat =
                (with_vat(last.sales, vat) - last.sales) - (with_vat(last.purchases, vat) - last.purchases);
            let manual: Vec<(Manual, usize, i64)> = stored
                .iter()
                .filter(|f| f.entity == e.code)
                .filter_map(|f| {
                    let cat = Manual::from_key(&f.flow.category)?;
                    let i = months.iter().position(|m| *m == f.flow.period)?;
                    Some((cat, i, f.flow.cents))
                })
                .collect();
            let input = EntityInput {
                opening_cash: x.net_cash,
                opening_receivables: x.receivables,
                opening_payables: x.payables,
                vat_bps: vat,
                dso,
                dpo,
                closing_vat,
                months: flows
                    .remove(&e.code)
                    .unwrap_or_else(|| vec![MonthFlows::default(); months.len()]),
                manual,
                investments: covered
                    .iter()
                    .flat_map(|(code, in_year)| {
                        planned
                            .iter()
                            .filter(|p| p.version == *code && p.entity == e.code)
                            .flat_map(move |p| payments(p, p.vat_bps.unwrap_or(vat)))
                            .filter_map(|c| {
                                let i = in_year.iter().position(|m| !m.is_empty() && *m == c.period)?;
                                Some((i, c.net, c.vat))
                            })
                    })
                    .collect(),
            };
            if req.entity.as_ref().is_none_or(|x| *x == e.code) {
                plans.push(plan::entity_plan(&input));
            }
            entities.push(PlanEntity {
                entity: e.code.clone(),
                name: e.name.clone(),
                vat_bps: i32::try_from(vat).unwrap_or(0),
                setting,
                dso: i32::try_from(dso).unwrap_or(0),
                dpo: i32::try_from(dpo).unwrap_or(0),
                actual_dso: to_tenths(actual_dso),
                actual_dpo: to_tenths(actual_dpo),
                can_edit: allowed(
                    user.role,
                    &user.scope,
                    Permission::EditData,
                    Target::Entity(&e.code),
                ),
            });
        }
        if req.entity.as_ref().is_some_and(|x| !scope.contains(x)) {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        let monthly = plan::sum(&plans, months.len());
        let (columns, result) = if req.horizon == PlanHorizon::Weeks13 {
            let (weeks, cover) = plan::weeks(&months, WEEKS);
            let weekly = plan::to_weeks(&monthly, &months, &cover);
            let cols: Vec<PlanColumn> = weeks
                .into_iter()
                .map(|w| PlanColumn {
                    key: w.start.clone(),
                    start: Some(w.start),
                    end: Some(w.end),
                })
                .collect();
            (cols, weekly)
        } else {
            let cols: Vec<PlanColumn> = months
                .iter()
                .map(|m| PlanColumn {
                    key: m.clone(),
                    start: None,
                    end: None,
                })
                .collect();
            (cols, monthly)
        };
        let manual_keys: BTreeSet<&str> = Manual::ALL.iter().map(|m| m.key()).collect();
        let lines: Vec<PlanLine> = result
            .lines
            .iter()
            .map(|l| PlanLine {
                key: l.key.to_owned(),
                total: if l.key == "closingCash" {
                    l.values.last().copied().unwrap_or(result.opening_cash)
                } else {
                    l.values.iter().sum()
                },
                values: l.values.clone(),
                manual: manual_keys.contains(l.key),
            })
            .collect();
        let closing_cash = result
            .line("closingCash")
            .map(|l| l.values.clone())
            .unwrap_or_default();
        let lowest = closing_cash.iter().enumerate().min_by_key(|(_, v)| **v);
        let flows_of = req
            .entity
            .as_ref()
            .map(|x| {
                stored
                    .iter()
                    .filter(|f| f.entity == *x && months.contains(&f.flow.period))
                    .map(|f| f.flow.clone())
                    .collect()
            })
            .unwrap_or_default();
        let sources = settings
            .versions
            .iter()
            .filter(|v| SOURCES.contains(&v.kind.as_str()) && v.fiscal_year == version.fiscal_year)
            .map(|v| v.code.clone())
            .collect();
        let periods = g.periods.iter().filter(|p| **p <= closing).cloned().collect();
        Ok(TreasuryPlanView {
            version: req.version,
            period: g.period.clone(),
            periods,
            currency: g.currency.clone(),
            horizon: req.horizon,
            entity: req.entity,
            sources,
            sources_used,
            months,
            opening_cash: result.opening_cash,
            lowest_cash: lowest.map(|(_, v)| *v),
            lowest_column: lowest
                .and_then(|(i, _)| columns.get(i))
                .map(|c: &PlanColumn| c.key.clone()),
            negative_columns: u32::try_from(closing_cash.iter().filter(|v| **v < 0).count()).unwrap_or(0),
            columns,
            lines,
            entities,
            flows: flows_of,
            warnings,
        })
    }

    /// Changes the delays of an entity (journaled).
    pub fn treasury_plan_set_delays(&mut self, req: TreasuryDelayRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let s = req.setting;
        if !(0..=36_500).contains(&s.dso) || !(0..=36_500).contains(&s.dpo) {
            return Err(err("INVALID_INPUT", "treasuryPlan.errors.delay"));
        }
        if !self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .any(|e| e.code == req.entity)
        {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        let before = self.delay_settings()?.get(&req.entity).copied();
        let json = serde_json::to_string(&(&req.entity, &s)).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(DELAYS, &req.entity, 0, &json)
            .map_err(store)?;
        self.audit(
            now_ms,
            "TREASURY_DELAYS",
            "entity",
            &req.entity,
            before.as_ref(),
            Some(&s),
        )
    }

    /// Writes flows entered by hand for an entity (journaled).
    pub fn treasury_plan_save_flows(&mut self, req: TreasuryFlowsRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        if !self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .any(|e| e.code == req.entity)
        {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        for f in &req.flows {
            let cat = Manual::from_key(&f.category)
                .ok_or_else(|| err("INVALID_INPUT", "treasuryPlan.errors.flow"))?;
            if treasury::parse(&f.period).is_none() || (!cat.signed() && f.cents < 0) {
                return Err(err("INVALID_INPUT", "treasuryPlan.errors.flow"));
            }
        }
        for f in &req.flows {
            let key = flow_key(&req.entity, &f.category, &f.period);
            if f.cents == 0 {
                self.repo.delete_catalog(FLOWS, &key).map_err(store)?;
            } else {
                let stored = StoredFlow {
                    entity: req.entity.clone(),
                    flow: f.clone(),
                };
                let json = serde_json::to_string(&stored).map_err(|e| err_internal(&e))?;
                self.repo.put_catalog(FLOWS, &key, 0, &json).map_err(store)?;
            }
        }
        self.audit(
            now_ms,
            "TREASURY_FLOWS",
            "entity",
            &req.entity,
            None::<&()>,
            Some(&req.flows),
        )
    }
}
