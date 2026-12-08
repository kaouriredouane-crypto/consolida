//! Consolidated trial balance (v1.5.0): balance-sheet positions (classes 1
//! to 5, batches POSITIONS) at a closing month, and the result accounts
//! (classes 6 and 7, batches AMOUNTS) cumulated up to that month, one
//! column per entity, the intragroup eliminations and the group total.
//!
//! - Each entity takes its last positions on or before the closing month.
//! - Another currency is converted at the closing rate (`CLOSE`) for the
//!   balance sheet and at the version's rate, month by month, for the
//!   result; the difference is shown on « Écart de conversion ».
//! - Intragroup balances are found by the partner column of the import
//!   or, for the result, by the intragroup rules of the settings.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use super::import_ops::POSITIONS_KIND;
use super::{err, store, ProjectService, ServiceResult};
use crate::balance::{self, chart, BalanceRowKind, Entry, PairCheck};
use crate::consolidation::dataset::{default_rate_type, parse_period};
use crate::consolidation::fx::{convert, Lookup, Rates};
use crate::project::data::Fact;
use crate::project::settings::ProjectSettings as Settings;

/// Lines shown at most in the detail of a cell.
pub(super) const MAX_SOURCES: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BalanceRequest {
    pub version: String,
    /// Closing month `AAAA-MM`; `None`: the last month with data.
    pub period: Option<String>,
    /// 1 (class) to 4 (account) digits.
    pub depth: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BalanceDrillRequest {
    pub request: BalanceRequest,
    pub kind: BalanceRowKind,
    pub code: String,
    /// `None`: every entity.
    pub entity: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BalanceRow {
    pub kind: BalanceRowKind,
    pub code: String,
    pub label_fr: String,
    pub label_en: String,
    /// Same order as `BalanceView.entities`.
    #[cfg_attr(feature = "ts", ts(type = "number[]"))]
    pub entities: Vec<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub aggregate: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub eliminations: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub consolidated: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BalanceEntity {
    pub code: String,
    pub name: String,
    pub currency: String,
    /// Month of the positions taken, if any.
    pub positions_period: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BalanceWarning {
    /// i18n key under `balance.warnings`.
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BalanceView {
    pub version: String,
    pub period: Option<String>,
    /// Months with data in the version, for the closing month picker.
    pub periods: Vec<String>,
    pub depth: u8,
    pub currency: String,
    pub entities: Vec<BalanceEntity>,
    pub rows: Vec<BalanceRow>,
    /// Subtotal of each class (1 to 7), then of the dedicated lines.
    pub classes: Vec<BalanceRow>,
    pub total: BalanceRow,
    pub pairs: Vec<PairCheck>,
    pub warnings: Vec<BalanceWarning>,
}

/// One source line of the balance, after conversion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BalanceSource {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub batch: i64,
    pub row: u32,
    pub entity: String,
    pub period: String,
    pub source_code: String,
    pub source_label: String,
    pub partner: Option<String>,
    /// In the entity's currency, debit − credit.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub original_cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
}

/// Entries of the balance with their sources (same order).
pub(super) struct Gathered {
    pub(super) period: Option<String>,
    pub(super) periods: Vec<String>,
    pub(super) currency: String,
    pub(super) entities: Vec<BalanceEntity>,
    pub(super) entries: Vec<Entry>,
    pub(super) sources: Vec<BalanceSource>,
    pub(super) translation: BTreeMap<String, i64>,
    pub(super) warnings: Vec<BalanceWarning>,
}

fn digits(code: &str) -> bool {
    !code.is_empty() && code.chars().all(|c| c.is_ascii_digit())
}

/// CGNC number and sense of a result fact: its group account (or that
/// account's CGNC reference), else its source code; products are credits.
fn result_code(s: &Settings, f: &Fact) -> (String, bool) {
    let account = f
        .data
        .account
        .as_deref()
        .and_then(|a| s.accounts.iter().find(|x| x.code == a));
    let code = match account {
        Some(a) if digits(&a.code) => a.code.clone(),
        Some(a) => a.cgnc_ref.clone().filter(|c| digits(c)).unwrap_or_default(),
        None if digits(&f.data.source_code) => f.data.source_code.clone(),
        None => String::new(),
    };
    let product = account.map_or(code.starts_with('7'), |a| a.nature == "PRODUIT");
    (code, product)
}

impl ProjectService {
    pub(super) fn gather(&mut self, req: &BalanceRequest, now_ms: i64) -> ServiceResult<Gathered> {
        let scope = self.view_scope(now_ms)?;
        let settings = self.load_settings()?;
        let version = settings
            .versions
            .iter()
            .find(|v| v.code == req.version)
            .cloned()
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let currency = self
            .repo
            .meta()
            .map_err(store)?
            .map(|m| m.currency)
            .unwrap_or_default();
        let entities: Vec<_> = self
            .repo
            .entities()
            .map_err(store)?
            .into_iter()
            .filter(|e| scope.covers_entity(&e.code))
            .collect();
        let known: HashMap<&str, &str> = entities
            .iter()
            .map(|e| (e.code.as_str(), e.currency.as_str()))
            .collect();
        let positions: Vec<Fact> = self
            .repo
            .active_facts(POSITIONS_KIND, &version.code)
            .map_err(store)?
            .into_iter()
            .filter(|f| known.contains_key(f.data.entity.as_str()))
            .collect();
        let amounts: Vec<Fact> = self
            .repo
            .active_facts("AMOUNTS", &version.code)
            .map_err(store)?
            .into_iter()
            .filter(|f| known.contains_key(f.data.entity.as_str()))
            .collect();
        let periods: Vec<String> = positions
            .iter()
            .chain(&amounts)
            .map(|f| f.data.period.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let period = req
            .period
            .clone()
            .filter(|p| parse_period(p).is_some())
            .or_else(|| positions.iter().map(|f| f.data.period.clone()).max())
            .or_else(|| periods.last().cloned());
        let until = |p: &str| period.as_deref().is_none_or(|end| p <= end);
        // Last positions of each entity on or before the closing month.
        let mut last: HashMap<&str, &str> = HashMap::new();
        for f in positions.iter().filter(|f| until(&f.data.period)) {
            let e = last
                .entry(f.data.entity.as_str())
                .or_insert(f.data.period.as_str());
            if f.data.period.as_str() > *e {
                *e = f.data.period.as_str();
            }
        }
        let rates = Rates::new(&settings.rates);
        let flow_type = version
            .fx_rate_type
            .clone()
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| default_rate_type(&version.kind).to_owned());
        let mut warnings: Vec<BalanceWarning> = Vec::new();
        let mut rate = |from: &str, kind: &str, p: &str| {
            let n = parse_period(p)?;
            match rates.lookup(from, &currency, kind, n) {
                Lookup::Found { rate, .. } => Some(rate),
                Lookup::Missing => {
                    let w = BalanceWarning {
                        key: "rateMissing".into(),
                        value: format!("{from} → {currency} · {kind} · {p}"),
                    };
                    if !warnings.contains(&w) {
                        warnings.push(w);
                    }
                    None
                }
            }
        };
        let ic: HashMap<(&str, &str), Option<&str>> = settings
            .ic_rules
            .iter()
            .map(|r| ((r.entity.as_str(), r.account.as_str()), r.partner.as_deref()))
            .collect();
        let mut entries = Vec::new();
        let mut sources = Vec::new();
        let mut translation: BTreeMap<String, i64> = BTreeMap::new();
        let mut push = |f: &Fact, code: String, original: i64, cents: i64, partner: Option<String>| {
            entries.push(Entry {
                entity: f.data.entity.clone(),
                code,
                partner: partner.clone(),
                cents,
            });
            sources.push(BalanceSource {
                batch: f.batch,
                row: f.data.row,
                entity: f.data.entity.clone(),
                period: f.data.period.clone(),
                source_code: f.data.source_code.clone(),
                source_label: f.data.source_label.clone(),
                partner,
                original_cents: original,
                cents,
            });
        };
        for f in &positions {
            let entity = f.data.entity.as_str();
            if last.get(entity) != Some(&f.data.period.as_str()) {
                continue;
            }
            let from = known.get(entity).copied().unwrap_or_default();
            let Some(r) = rate(from, "CLOSE", &f.data.period) else {
                continue;
            };
            let code = if digits(&f.data.source_code) {
                f.data.source_code.clone()
            } else {
                String::new()
            };
            push(
                f,
                code,
                f.data.cents,
                convert(f.data.cents, r),
                f.data.partner.clone(),
            );
        }
        // Result cumulated up to the closing month; the translation
        // difference is what the closing rate would give on top.
        let mut result_by_entity: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
        for f in amounts.iter().filter(|f| until(&f.data.period)) {
            let entity = f.data.entity.as_str();
            let from = known.get(entity).copied().unwrap_or_default();
            let Some(r) = rate(from, &flow_type, &f.data.period) else {
                continue;
            };
            let (code, product) = result_code(&settings, f);
            let original = if product { -f.data.cents } else { f.data.cents };
            let cents = convert(original, r);
            let rule = f
                .data
                .account
                .as_deref()
                .and_then(|a| ic.get(&(entity, a)).copied());
            let partner = match rule {
                Some(Some(p)) => Some(p.to_owned()),
                _ => f.data.partner.clone(),
            };
            let sum = result_by_entity.entry(entity).or_default();
            sum.0 += original;
            sum.1 += cents;
            push(f, code, original, cents, partner);
        }
        for (entity, (original, converted)) in result_by_entity {
            let from = known.get(entity).copied().unwrap_or_default();
            if from == currency {
                continue;
            }
            if let (Some(p), Some(_)) = (last.get(entity), period.as_deref()) {
                if let Some(r) = rate(from, "CLOSE", p) {
                    translation.insert(entity.to_owned(), convert(original, r) - converted);
                }
            }
        }
        let with_data: BTreeSet<&str> = entries.iter().map(|e| e.entity.as_str()).collect();
        let entities = entities
            .iter()
            .filter(|e| with_data.contains(e.code.as_str()))
            .map(|e| BalanceEntity {
                code: e.code.clone(),
                name: e.name.clone(),
                currency: e.currency.clone(),
                positions_period: last.get(e.code.as_str()).map(|p| (*p).to_owned()),
            })
            .collect();
        Ok(Gathered {
            period,
            periods,
            currency,
            entities,
            entries,
            sources,
            translation,
            warnings,
        })
    }

    /// The consolidated balance of a version at a closing month.
    pub fn balance(&mut self, req: BalanceRequest, now_ms: i64) -> ServiceResult<BalanceView> {
        let depth = usize::from(req.depth.clamp(1, 4));
        let settings = self.load_settings()?;
        let g = self.gather(&req, now_ms)?;
        let codes: Vec<String> = g.entities.iter().map(|e| e.code.clone()).collect();
        let mut b = balance::consolidate(&codes, &g.entries, depth);
        balance::add_translation(&mut b, &codes, &g.translation);
        // Label of a line: the CGNC table, the group chart, the imported
        // line, the closest CGNC parent, in this order.
        let imported: HashMap<&str, &str> = g
            .sources
            .iter()
            .zip(&g.entries)
            .map(|(s, e)| (e.code.as_str(), s.source_label.as_str()))
            .collect();
        let label = |kind: BalanceRowKind, code: &str| -> (String, String) {
            if kind != BalanceRowKind::Account {
                return (String::new(), String::new());
            }
            if let Some((fr, en)) = chart::label(code) {
                return (fr.into(), en.into());
            }
            if let Some(a) = settings.accounts.iter().find(|a| a.code == code) {
                return (a.label_fr.clone(), a.label_en.clone());
            }
            if let Some(l) = imported.get(code).filter(|l| !l.is_empty()) {
                return ((*l).to_owned(), (*l).to_owned());
            }
            chart::closest(code).map_or_else(
                || (code.to_owned(), code.to_owned()),
                |(fr, en)| (fr.into(), en.into()),
            )
        };
        let row = |kind: BalanceRowKind, code: &str, l: &balance::Line| {
            let (label_fr, label_en) = label(kind, code);
            BalanceRow {
                kind,
                code: code.to_owned(),
                label_fr,
                label_en,
                entities: l.entities.clone(),
                aggregate: l.aggregate(),
                eliminations: l.eliminations,
                consolidated: l.consolidated(),
            }
        };
        let rows: Vec<BalanceRow> = b.lines.iter().map(|((k, c), l)| row(*k, c, l)).collect();
        let width = codes.len();
        let mut classes: BTreeMap<(BalanceRowKind, String), balance::Line> = BTreeMap::new();
        let mut total = balance::Line {
            entities: vec![0; width],
            eliminations: 0,
        };
        for ((k, c), l) in &b.lines {
            let class = if *k == BalanceRowKind::Account {
                c.chars().take(1).collect()
            } else {
                String::new()
            };
            let sub = classes.entry((*k, class)).or_insert_with(|| balance::Line {
                entities: vec![0; width],
                eliminations: 0,
            });
            for (i, v) in l.entities.iter().enumerate() {
                sub.entities[i] += v;
                total.entities[i] += v;
            }
            sub.eliminations += l.eliminations;
            total.eliminations += l.eliminations;
        }
        let mut warnings = g.warnings;
        for (i, e) in g.entities.iter().enumerate() {
            if e.positions_period.is_some() && total.entities.get(i).copied().unwrap_or(0) != 0 {
                warnings.push(BalanceWarning {
                    key: "unbalanced".into(),
                    value: e.code.clone(),
                });
            }
        }
        if g.entries
            .iter()
            .all(|e| balance::side_of(&e.code) != balance::BalanceSide::Sheet)
            && !g.entries.is_empty()
        {
            warnings.push(BalanceWarning {
                key: "noPositions".into(),
                value: req.version.clone(),
            });
        }
        let classes = classes
            .iter()
            .map(|((k, c), l)| {
                let mut r = row(*k, c, l);
                if *k == BalanceRowKind::Account {
                    let (fr, en) = chart::label(c).unwrap_or_default();
                    r.label_fr = fr.into();
                    r.label_en = en.into();
                }
                r
            })
            .collect();
        Ok(BalanceView {
            version: req.version.clone(),
            period: g.period,
            periods: g.periods,
            depth: req.depth.clamp(1, 4),
            currency: g.currency,
            entities: g.entities,
            rows,
            classes,
            total: row(BalanceRowKind::Account, "", &total),
            pairs: b.pairs,
            warnings,
        })
    }

    /// Source lines of a cell of the balance (CLAUDE.md §6.8).
    pub fn balance_drill(
        &mut self,
        req: BalanceDrillRequest,
        now_ms: i64,
    ) -> ServiceResult<Vec<BalanceSource>> {
        let g = self.gather(&req.request, now_ms)?;
        Ok(g.entries
            .iter()
            .zip(g.sources)
            .filter(|(e, _)| req.entity.as_deref().is_none_or(|x| x == e.entity))
            .filter(|(e, _)| match req.kind {
                BalanceRowKind::Account => !e.code.is_empty() && e.code.starts_with(&req.code),
                BalanceRowKind::Unclassified => e.code.is_empty(),
                BalanceRowKind::SheetGap | BalanceRowKind::ResultGap => {
                    e.partner.is_some()
                        && !e.code.is_empty()
                        && (balance::side_of(&e.code) == balance::BalanceSide::Sheet)
                            == (req.kind == BalanceRowKind::SheetGap)
                }
                BalanceRowKind::Translation => false,
            })
            .map(|(_, s)| s)
            .take(MAX_SOURCES)
            .collect())
    }
}
