//! Fixed assets (v1.7.0): the register of each entity (`fixed_asset` in
//! the catalog, key `entity|code`), its movements and depreciation over
//! the fiscal year to a closing month, and their reconciliation with the
//! balance of an actual version (gross values of class 2, depreciation of
//! 28, depreciation expense of 6191 to 6193).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use super::balance_ops::BalanceWarning;
use super::settings_ops::err_internal;
use super::statements_ops::balance_req;
use super::{err, store, ProjectService, ServiceResult, Target};
use crate::assets::{self, Asset, PlanYear};
use crate::balance::chart;
use crate::project::workflow::fiscal_range;
use crate::security::permissions::{allowed, Permission};

pub(crate) const ASSETS: &str = "fixed_asset";
const DOTATIONS: [&str; 3] = ["6191", "6192", "6193"];

pub(crate) fn asset_key(entity: &str, code: &str) -> String {
    format!("{entity}|{code}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AssetsRequest {
    /// Actual version of the balance reconciled.
    pub version: String,
    /// Closing month; `None`: the last month with a balance sheet.
    pub period: Option<String>,
    /// One entity, or the group.
    pub entity: Option<String>,
}

/// Movements of a rubric over the fiscal year, from the register, and
/// its balances at the closing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AssetRubric {
    /// `233`, or `total`.
    pub rubric: String,
    pub label_fr: String,
    pub label_en: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gross_opening: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub acquisitions: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub disposals: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gross_closing: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub dep_opening: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub dotations: i64,
    /// Depreciation of the assets disposed of, written back.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reversals: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub dep_closing: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub net: i64,
    /// Gross value and depreciation in the balance at the closing.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub balance_gross: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub balance_dep: i64,
    /// Balance − register.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gross_gap: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub dep_gap: i64,
}

/// Depreciation expense of the fiscal year: register and balance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DotationCheck {
    /// `6191`, `6192`, `6193`.
    pub account: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub register: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub balance: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub gap: i64,
}

/// One asset with its figures at the closing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AssetRow {
    pub asset: Asset,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub dep_opening: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub dotation: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub dep_closing: i64,
    /// Net book value at the closing (0 once disposed of).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub net: i64,
    /// Disposed of by the closing.
    pub disposed: bool,
    /// Net value at the disposal and gain (+) or loss (−).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub disposal_net: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub disposal_gain: Option<i64>,
    pub can_edit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AssetEntity {
    pub entity: String,
    pub name: String,
    /// First day of its fiscal year.
    pub fy_start: String,
    pub can_edit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AssetsView {
    pub version: String,
    pub period: Option<String>,
    pub periods: Vec<String>,
    pub currency: String,
    pub entity: Option<String>,
    /// Last day of the closing month.
    pub closing: Option<String>,
    pub fiscal_year: i32,
    /// One line per rubric, then the total.
    pub rubrics: Vec<AssetRubric>,
    pub total: AssetRubric,
    pub dotations: Vec<DotationCheck>,
    pub assets: Vec<AssetRow>,
    pub entities: Vec<AssetEntity>,
    pub warnings: Vec<BalanceWarning>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AssetPlanRequest {
    pub entity: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AssetPlanView {
    pub asset: Asset,
    /// Declining coefficient (hundredths) and annual rate (basis points).
    pub coefficient: Option<i32>,
    pub rate_bps: Option<i32>,
    pub depreciation_account: Option<String>,
    pub dotation_account: Option<String>,
    pub years: Vec<PlanYear>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AssetSaveRequest {
    pub asset: Asset,
    /// Code before an edit (renaming); `None` for a new asset.
    pub previous_code: Option<String>,
}

fn rubric_of(code: &str) -> Option<String> {
    assets::rubric(code)
}

fn add(into: &mut AssetRubric, from: &AssetRubric) {
    into.gross_opening += from.gross_opening;
    into.acquisitions += from.acquisitions;
    into.disposals += from.disposals;
    into.gross_closing += from.gross_closing;
    into.dep_opening += from.dep_opening;
    into.dotations += from.dotations;
    into.reversals += from.reversals;
    into.dep_closing += from.dep_closing;
    into.net += from.net;
    into.balance_gross += from.balance_gross;
    into.balance_dep += from.balance_dep;
    into.gross_gap += from.gross_gap;
    into.dep_gap += from.dep_gap;
}

impl ProjectService {
    /// Every asset of the register.
    pub(crate) fn register(&self) -> ServiceResult<Vec<Asset>> {
        let mut out: Vec<Asset> = self
            .repo
            .catalog(ASSETS)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<Asset>(j).ok())
            .collect();
        out.sort_by(|a, b| (&a.entity, &a.account, &a.code).cmp(&(&b.entity, &b.account, &b.code)));
        Ok(out)
    }

    pub(crate) fn put_asset(&mut self, a: &Asset) -> ServiceResult<()> {
        let json = serde_json::to_string(a).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(ASSETS, &asset_key(&a.entity, &a.code), 0, &json)
            .map_err(store)
    }

    /// Register, movements of the fiscal year and reconciliation.
    pub fn assets(&mut self, req: AssetsRequest, now_ms: i64) -> ServiceResult<AssetsView> {
        let user = self.guard(now_ms, false)?;
        let settings = self.load_settings()?;
        let version = settings
            .versions
            .iter()
            .find(|v| v.code == req.version)
            .cloned()
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let g = self.gather(&balance_req(&req.version, req.period.clone()), now_ms)?;
        let scope: BTreeSet<String> = g.entities.iter().map(|e| e.code.clone()).collect();
        if req.entity.as_ref().is_some_and(|e| !scope.contains(e)) {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        let picked = |e: &str| scope.contains(e) && req.entity.as_deref().is_none_or(|x| x == e);
        let all = self.repo.entities().map_err(store)?;
        let fy_month: HashMap<String, u32> = all.iter().map(|e| (e.code.clone(), e.fy_start_month)).collect();
        let closing = g.period.as_deref().and_then(assets::month_end);
        let mut warnings = g.warnings.clone();

        let entities: Vec<AssetEntity> = g
            .entities
            .iter()
            .map(|e| {
                let start = fy_month.get(&e.code).copied().unwrap_or(1);
                AssetEntity {
                    entity: e.code.clone(),
                    name: e.name.clone(),
                    fy_start: format!("{}-01", fiscal_range(version.fiscal_year, start).0),
                    can_edit: allowed(
                        user.role,
                        &user.scope,
                        Permission::EditData,
                        Target::Entity(&e.code),
                    ),
                }
            })
            .collect();
        let starts: HashMap<&str, i64> = entities
            .iter()
            .filter_map(|e| assets::day(&e.fy_start).map(|d| (e.entity.as_str(), d)))
            .collect();

        let mut rubrics: BTreeMap<String, AssetRubric> = BTreeMap::new();
        let mut register_dot: BTreeMap<&str, i64> = BTreeMap::new();
        let mut rows = Vec::new();
        let register = self.register()?;
        for a in register.iter().filter(|a| picked(&a.entity)) {
            let (Some(close), Some(&open_day), Some(r)) =
                (closing, starts.get(a.entity.as_str()), rubric_of(&a.account))
            else {
                continue;
            };
            let fm = fy_month.get(&a.entity).copied().unwrap_or(1);
            let opening = open_day - 1;
            let start = assets::day(&a.in_service).unwrap_or(i64::MAX);
            if start > close {
                continue;
            }
            let dep_open = assets::depreciation_at(a, fm, opening);
            let dep_close = assets::depreciation_at(a, fm, close);
            let held_open = a.held_on(opening);
            let disposed = a.disposed_by(close);
            let line = rubrics.entry(r.clone()).or_default();
            if held_open {
                line.gross_opening += a.cost;
                line.dep_opening += dep_open;
            } else if !a.disposed_by(opening) {
                line.acquisitions += a.cost;
            }
            let disposed_now = disposed && !a.disposed_by(opening);
            if disposed_now {
                line.disposals += a.cost;
                line.reversals += dep_close;
            }
            let dotation = if a.disposed_by(opening) {
                0
            } else {
                dep_close - dep_open
            };
            line.dotations += dotation;
            if !disposed {
                line.gross_closing += a.cost;
                line.dep_closing += dep_close;
            }
            if let Some(acc) = assets::dotation_account(&a.account) {
                *register_dot.entry(acc).or_default() += dotation;
            }
            if a.disposed_by(opening) {
                continue;
            }
            let result = disposed.then(|| assets::disposal_result(a, fm)).flatten();
            rows.push(AssetRow {
                asset: a.clone(),
                dep_opening: dep_open,
                dotation,
                dep_closing: dep_close,
                net: if disposed { 0 } else { a.cost - dep_close },
                disposed,
                disposal_net: result.map(|r| r.0),
                disposal_gain: result.map(|r| r.1),
                can_edit: allowed(
                    user.role,
                    &user.scope,
                    Permission::EditData,
                    Target::Entity(&a.entity),
                ),
            });
        }
        // Balances at the closing.
        let mut balance_dot: BTreeMap<&str, i64> = BTreeMap::new();
        for e in g.entries.iter().filter(|e| picked(&e.entity)) {
            if let Some(r) = rubric_of(&e.code) {
                rubrics.entry(r).or_default().balance_gross += e.cents;
            } else if let Some(r) = e.code.strip_prefix("28").and_then(|rest| rest.get(..2)) {
                rubrics.entry(format!("2{r}")).or_default().balance_dep -= e.cents;
            } else if let Some(acc) = DOTATIONS.iter().find(|d| e.code.starts_with(**d)) {
                *balance_dot.entry(acc).or_default() += e.cents;
            }
        }
        let mut total = AssetRubric {
            rubric: "total".into(),
            ..AssetRubric::default()
        };
        let lines: Vec<AssetRubric> = rubrics
            .into_iter()
            .map(|(r, mut l)| {
                let (fr, en) = chart::closest(&r).unwrap_or(("", ""));
                l.label_fr = fr.into();
                l.label_en = en.into();
                l.net = l.gross_closing - l.dep_closing;
                l.gross_gap = l.balance_gross - l.gross_closing;
                l.dep_gap = l.balance_dep - l.dep_closing;
                l.rubric = r;
                add(&mut total, &l);
                l
            })
            .collect();
        let dotations: Vec<DotationCheck> = DOTATIONS
            .iter()
            .map(|acc| {
                let register = register_dot.get(acc).copied().unwrap_or(0);
                let balance = balance_dot.get(acc).copied().unwrap_or(0);
                DotationCheck {
                    account: (*acc).into(),
                    register,
                    balance,
                    gap: balance - register,
                }
            })
            .filter(|d| d.register != 0 || d.balance != 0)
            .collect();
        if rows.is_empty() {
            warnings.push(BalanceWarning {
                key: "noAssets".into(),
                value: String::new(),
            });
        } else if total.gross_gap != 0 || total.dep_gap != 0 || dotations.iter().any(|d| d.gap != 0) {
            warnings.push(BalanceWarning {
                key: "assetGaps".into(),
                value: String::new(),
            });
        }
        let fiscal_year = g
            .period
            .as_deref()
            .and_then(|p| p.split_once('-'))
            .and_then(|(y, m)| Some((y.parse::<i32>().ok()?, m.parse::<u32>().ok()?)))
            .map(|(y, m)| {
                let fm = entities
                    .first()
                    .and_then(|e| fy_month.get(&e.entity))
                    .copied()
                    .unwrap_or(1);
                assets::fiscal_year(y, m, fm)
            })
            .unwrap_or(version.fiscal_year);
        Ok(AssetsView {
            version: version.code,
            period: g.period.clone(),
            periods: g.periods.clone(),
            currency: g.currency.clone(),
            entity: req.entity,
            closing: closing.map(assets::date),
            fiscal_year,
            rubrics: lines,
            total,
            dotations,
            assets: rows,
            entities,
            warnings,
        })
    }

    /// Depreciation plan of one asset.
    pub fn asset_plan(&mut self, req: AssetPlanRequest, now_ms: i64) -> ServiceResult<AssetPlanView> {
        let scope = self.view_scope(now_ms)?;
        if !scope.covers_entity(&req.entity) {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        let a = self
            .register()?
            .into_iter()
            .find(|a| a.entity == req.entity && a.code == req.code)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let fm = self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .find(|e| e.code == a.entity)
            .map_or(1, |e| e.fy_start_month);
        let years = a.life_months / 12;
        let coefficient = (a.method == assets::Method::Declining)
            .then(|| assets::coefficient(years))
            .flatten();
        let rate_bps = match a.method {
            assets::Method::None => None,
            assets::Method::Linear => i32::try_from(120_000 / i64::from(a.life_months.max(1))).ok(),
            assets::Method::Declining => {
                coefficient.and_then(|c| i32::try_from(c * 100 / i64::from(years.max(1))).ok())
            }
        };
        Ok(AssetPlanView {
            years: assets::plan(&a, fm),
            coefficient: coefficient.and_then(|c| i32::try_from(c).ok()),
            rate_bps,
            depreciation_account: assets::depreciation_account(&a.account),
            dotation_account: assets::dotation_account(&a.account).map(str::to_owned),
            asset: a,
        })
    }

    /// Creates or changes an asset of the register.
    pub fn asset_save(&mut self, req: AssetSaveRequest, now_ms: i64) -> ServiceResult<()> {
        let mut a = req.asset;
        a.entity = a.entity.trim().to_ascii_uppercase();
        a.code = a.code.trim().to_owned();
        a.label = a.label.trim().to_owned();
        a.account = a.account.trim().to_owned();
        self.require(now_ms, Permission::EditData, Target::Entity(&a.entity))?;
        if !self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .any(|e| e.code == a.entity)
        {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        a.validate().map_err(|k| err("INVALID_INPUT", k))?;
        let register = self.register()?;
        let previous = req.previous_code.as_deref().map(str::trim);
        let before = previous.and_then(|p| {
            register
                .iter()
                .find(|x| x.entity == a.entity && x.code == p)
                .cloned()
        });
        if previous.is_some() && before.is_none() {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        let renamed = previous.is_some_and(|p| p != a.code);
        if (previous.is_none() || renamed)
            && register.iter().any(|x| x.entity == a.entity && x.code == a.code)
        {
            return Err(err("CONFLICT", "assets.errors.duplicate"));
        }
        if let (true, Some(p)) = (renamed, previous) {
            self.repo
                .delete_catalog(ASSETS, &asset_key(&a.entity, p))
                .map_err(store)?;
        }
        self.put_asset(&a)?;
        self.audit(
            now_ms,
            "FIXED_ASSET",
            "fixed_asset",
            &asset_key(&a.entity, &a.code),
            before.as_ref(),
            Some(&a),
        )
    }

    /// Removes an asset from the register.
    pub fn asset_delete(&mut self, req: AssetPlanRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let before = self
            .register()?
            .into_iter()
            .find(|a| a.entity == req.entity && a.code == req.code)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        self.repo
            .delete_catalog(ASSETS, &asset_key(&req.entity, &req.code))
            .map_err(store)?;
        self.audit(
            now_ms,
            "FIXED_ASSET_DELETE",
            "fixed_asset",
            &asset_key(&req.entity, &req.code),
            Some(&before),
            None::<&()>,
        )
    }
}
