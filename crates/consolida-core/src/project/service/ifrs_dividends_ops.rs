//! Dividends entered for the IFRS statements (v1.9.3): catalog
//! `ifrs_dividend`, key `version|entity`. A trial balance does not show the
//! dividends; when entered, they take their own line in the statement of
//! changes in equity and in the statement of cash flows.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::ifrs::part;
use crate::security::permissions::{Permission, Target};
use crate::statutory::{Method, PerimeterRow};

const DIVIDENDS: &str = "ifrs_dividend";
/// 10 000 000 000 MAD.
const MAX_CENTS: i64 = 1_000_000_000_000;

/// Dividends paid by an entity during the fiscal year of a version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsDividend {
    pub version: String,
    pub entity: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsDividendRequest {
    pub version: String,
    pub entity: String,
    /// `None`: the entry is removed (the dividends are deduced again).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub cents: Option<i64>,
}

fn key(version: &str, entity: &str) -> String {
    format!("{version}|{entity}")
}

/// Dividends paid outside the group: those of the head of the group, and
/// the minority share of those of the subsidiaries integrated; the share of
/// the group in the latter is intragroup. `None` without any entry.
/// An entity whose dividends may be entered: the parent and the entities
/// consolidated by full or proportional method.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsDividendEntity {
    pub entity: String,
    pub name: String,
    /// The consolidating parent: its dividends leave the group.
    pub parent: bool,
    /// Share of a subsidiary's dividend paid to minorities, in basis points.
    pub minority_bps: u32,
}

/// The entities of the perimeter whose dividends may be entered.
pub(super) fn dividend_entities(
    perimeter: &[PerimeterRow],
    names: &[(String, String)],
) -> Vec<IfrsDividendEntity> {
    perimeter
        .iter()
        .filter(|p| matches!(p.method, Method::Parent | Method::Full | Method::Proportional))
        .map(|p| IfrsDividendEntity {
            entity: p.entity.clone(),
            name: names
                .iter()
                .find(|(c, _)| *c == p.entity)
                .map_or_else(|| p.entity.clone(), |(_, n)| n.clone()),
            parent: p.method == Method::Parent,
            minority_bps: if p.method == Method::Parent {
                0
            } else {
                p.factor_bps.saturating_sub(p.interest_bps)
            },
        })
        .collect()
}

pub(super) fn split(entered: &[IfrsDividend], perimeter: &[PerimeterRow]) -> Option<(i64, i64)> {
    if entered.is_empty() {
        return None;
    }
    let bps = |v: u32| Decimal::from(v) / Decimal::from(10_000);
    let (mut group, mut minority) = (0, 0);
    for d in entered {
        let Some(p) = perimeter.iter().find(|p| p.entity == d.entity) else {
            continue;
        };
        match p.method {
            Method::Parent => group += d.cents,
            Method::Full | Method::Proportional => {
                minority += part(Decimal::from(d.cents) * bps(p.factor_bps.saturating_sub(p.interest_bps)));
            }
            Method::Equity | Method::Excluded => {}
        }
    }
    Some((group, minority))
}

impl ProjectService {
    /// Dividends entered for a version.
    pub(crate) fn ifrs_dividends(&self, version: &str) -> ServiceResult<Vec<IfrsDividend>> {
        let mut out: Vec<IfrsDividend> = self
            .repo
            .catalog(DIVIDENDS)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<IfrsDividend>(j).ok())
            .filter(|d| d.version == version)
            .collect();
        out.sort_by(|a, b| a.entity.cmp(&b.entity));
        Ok(out)
    }

    /// Enters (or removes) the dividends of an entity; group roles only.
    pub fn ifrs_dividend_save(&mut self, req: IfrsDividendRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::ValidateVersion, Target::Global)?;
        let entity = req.entity.trim().to_ascii_uppercase();
        if !self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .any(|e| e.code == entity)
        {
            return Err(err("INVALID_INPUT", "ifrs.errors.unknownEntity"));
        }
        let settings = self.load_settings()?;
        let Some(version) = settings.versions.iter().find(|v| v.code == req.version) else {
            return Err(err("INVALID_INPUT", "ifrsStatements.errors.unknownVersion"));
        };
        if version.locked {
            let _ = self.audit(
                now_ms,
                "DENIED_LOCKED",
                "version",
                &req.version,
                None::<&()>,
                None::<&()>,
            );
            return Err(err("INVALID_INPUT", "import.errors.locked"));
        }
        if req.cents.is_some_and(|c| !(0..=MAX_CENTS).contains(&c)) {
            return Err(err("INVALID_INPUT", "ifrsStatements.errors.dividendAmount"));
        }
        let k = key(&req.version, &entity);
        let before = self
            .ifrs_dividends(&req.version)?
            .into_iter()
            .find(|d| d.entity == entity);
        let after = req.cents.map(|cents| IfrsDividend {
            version: req.version.clone(),
            entity: entity.clone(),
            cents,
        });
        match &after {
            Some(d) => {
                let json = serde_json::to_string(d).map_err(|e| err_internal(&e))?;
                self.repo.put_catalog(DIVIDENDS, &k, 0, &json).map_err(store)?;
            }
            None if before.is_some() => {
                self.repo.delete_catalog(DIVIDENDS, &k).map_err(store)?;
            }
            None => {}
        }
        self.audit(
            now_ms,
            "IFRS_DIVIDEND",
            DIVIDENDS,
            &k,
            before.as_ref(),
            after.as_ref(),
        )
    }
}
