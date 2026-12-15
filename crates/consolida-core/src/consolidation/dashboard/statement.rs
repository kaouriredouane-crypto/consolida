//! EX-D02: income statement by intermediate balances, expandable down to
//! the account, the entity and the BU, with N-1 and the full-year landing.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::super::analysis::{landing_report, variance_bps, LandingMethod, LandingRequest};
use super::super::dataset::{format_period, parse_period, Prepared};
use super::super::rows::Query;
use super::super::types::{Dim, EngineWarning, MarginCoverage, ToClassify};
use super::super::{consolidate, invalid};
use super::message::Headline;
use super::sources::{collect, SourceInfo};
use super::{system_after, DashboardRequest, BALANCES};
use crate::error::AppError;
use crate::project::settings::FAMILIES;
use crate::security::permissions::Scope;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum StatementKind {
    Family,
    Account,
    Entity,
    Bu,
    /// Intermediate balance (« solde intermédiaire de gestion »).
    Subtotal,
    /// Reciprocity gap or allocated structure costs.
    System,
}

/// Values of one line, signed by impact on the result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatementFigures {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reference: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub compare: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variance: i64,
    pub variance_bps: Option<i32>,
    pub favorable: bool,
    /// Same months of the previous year, when an N-1 version is given.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub prior: Option<i64>,
    /// Full-year landing (actual to date + remaining budget), for the
    /// lines of the chart when the compared version is an actual.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub landing: Option<i64>,
}

impl StatementFigures {
    fn new(sums: Sums, prior: bool, landing: Option<i64>) -> Self {
        let variance = sums.compare.saturating_sub(sums.reference);
        Self {
            reference: sums.reference,
            compare: sums.compare,
            variance,
            variance_bps: variance_bps(sums.reference, variance),
            favorable: variance >= 0,
            prior: prior.then_some(sums.prior),
            landing,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StatementRow {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: StatementKind,
    pub level: u32,
    /// Family, balance, system line, account, entity or BU code.
    pub code: String,
    pub has_children: bool,
    /// Drill-down key of the line (EX-D10).
    pub family: Option<String>,
    pub account: Option<String>,
    pub entity: Option<String>,
    pub bu: Option<String>,
    /// Lines summed by a balance (ids of family and system rows).
    pub members: Vec<String>,
    pub figures: StatementFigures,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PnlStatement {
    pub currency: String,
    pub reference: String,
    pub compare: String,
    /// N-1 version actually read (`None` when not given or unknown).
    pub prior: Option<String>,
    /// Months of the N-1 column.
    pub prior_from: Option<String>,
    pub prior_to: Option<String>,
    pub has_landing: bool,
    pub rows: Vec<StatementRow>,
    /// Coverage of the margin, for the compared version (EX-C20).
    pub coverage: Option<MarginCoverage>,
    pub warnings: Vec<EngineWarning>,
    pub to_classify: ToClassify,
    pub sources: SourceInfo,
    pub headline: Headline,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Sums {
    pub reference: i64,
    pub compare: i64,
    pub prior: i64,
}

impl Sums {
    fn add(&mut self, o: Sums) {
        self.reference = self.reference.saturating_add(o.reference);
        self.compare = self.compare.saturating_add(o.compare);
        self.prior = self.prior.saturating_add(o.prior);
    }

    fn is_zero(self) -> bool {
        self == Sums::default()
    }
}

/// (family, account, entity, bu) → sums.
type Leaves = BTreeMap<(String, String, String, String), Sums>;

fn leaves(
    data: &Prepared,
    req: &DashboardRequest,
    scope: &Scope,
    prior: Option<&str>,
) -> Result<(Leaves, super::super::types::ResultCube), AppError> {
    let dims = vec![Dim::Family, Dim::Account, Dim::Entity, Dim::Bu];
    let cube = consolidate(
        data,
        &req.query(vec![req.reference.clone(), req.compare.clone()], dims.clone()),
        scope,
    )?;
    let mut out: Leaves = BTreeMap::new();
    let key = |k: &[String]| -> (String, String, String, String) {
        let at = |i: usize| k.get(i).cloned().unwrap_or_default();
        (at(0), at(1), at(2), at(3))
    };
    for c in &cube.cells {
        let e = out.entry(key(&c.key)).or_default();
        e.reference = e.reference.saturating_add(c.values.first().copied().unwrap_or(0));
        e.compare = e.compare.saturating_add(c.values.get(1).copied().unwrap_or(0));
    }
    if let Some(prior) = prior {
        let (from, to) = shifted(req)?;
        let mut q = req.query(vec![prior.to_owned()], dims);
        // N-1 is read twelve months earlier, never aligned.
        q.align_to = None;
        q.from = from;
        q.to = to;
        for c in consolidate(data, &q, scope)?.cells {
            let e = out.entry(key(&c.key)).or_default();
            e.prior = e.prior.saturating_add(c.values.first().copied().unwrap_or(0));
        }
    }
    Ok((out, cube))
}

/// Months of the N-1 column: the same months, twelve months earlier.
fn shifted(req: &DashboardRequest) -> Result<(String, String), AppError> {
    let from =
        parse_period(&req.from).ok_or_else(|| invalid("consolidation.errors.period", req.from.clone()))?;
    let to = parse_period(&req.to).ok_or_else(|| invalid("consolidation.errors.period", req.to.clone()))?;
    Ok((format_period(from - 12), format_period(to - 12)))
}

/// Full-year landing of each line of the chart (account code → cents).
fn landings(
    data: &Prepared,
    req: &DashboardRequest,
    scope: &Scope,
) -> Result<Option<BTreeMap<String, i64>>, AppError> {
    let kind = |code: &str| {
        data.settings
            .versions
            .iter()
            .find(|v| v.code == code)
            .map(|v| v.kind.as_str())
    };
    if kind(&req.compare) != Some("REALISE") || kind(&req.reference).is_none_or(|k| k == "REALISE") {
        return Ok(None);
    }
    let report = landing_report(
        data,
        &LandingRequest {
            perimeter: req.perimeter.clone(),
            from: req.fiscal_from.clone(),
            to: req.fiscal_to.clone(),
            actual: req.compare.clone(),
            budget: req.reference.clone(),
            manual: None,
            last_actual: None,
            trend_months: 3,
            method: LandingMethod::BudgetRemaining,
            overrides: BTreeMap::new(),
            mode: req.mode,
            allocation: req.allocation,
        },
        scope,
    )?;
    Ok(Some(
        report
            .rows
            .into_iter()
            .filter_map(|r| Some((r.account?, r.landing)))
            .collect(),
    ))
}

/// The N-1 version, when it is known.
pub(crate) fn prior_version<'a>(data: &Prepared, req: &'a DashboardRequest) -> Option<&'a str> {
    req.prior
        .as_deref()
        .filter(|p| data.version_ix.contains_key(*p) && *p != req.compare)
}

struct Builder<'a> {
    data: &'a Prepared,
    leaves: &'a Leaves,
    prior: bool,
    landing: Option<&'a BTreeMap<String, i64>>,
    rows: Vec<StatementRow>,
}

impl Builder<'_> {
    fn row(&mut self, id: String, parent: Option<&str>, kind: StatementKind, code: &str, sums: Sums) {
        let level = match kind {
            StatementKind::Account => 1,
            StatementKind::Entity => 2,
            StatementKind::Bu => 3,
            _ => 0,
        };
        self.rows.push(StatementRow {
            id,
            parent_id: parent.map(str::to_owned),
            kind,
            level,
            code: code.to_owned(),
            has_children: false,
            family: None,
            account: None,
            entity: None,
            bu: None,
            members: Vec::new(),
            figures: StatementFigures::new(sums, self.prior, None),
        });
    }

    fn last(&mut self) -> Option<&mut StatementRow> {
        self.rows.last_mut()
    }

    /// One account (or system line) with its entities and BUs.
    fn account(&mut self, family: &str, account: &str, parent: Option<&str>, kind: StatementKind) -> Sums {
        let mut total = Sums::default();
        let mut by_entity: BTreeMap<usize, (Sums, Vec<(usize, Sums)>)> = BTreeMap::new();
        for ((f, a, e, b), s) in self.leaves {
            if f != family || a != account || s.is_zero() {
                continue;
            }
            total.add(*s);
            let ei = self.data.entity_ix.get(e).map_or(usize::MAX, |i| *i as usize);
            let bi = self.data.bu_ix.get(b).map_or(usize::MAX, |i| *i as usize);
            let entry = by_entity.entry(ei).or_default();
            entry.0.add(*s);
            entry.1.push((bi, *s));
        }
        if total.is_zero() {
            return total;
        }
        let id = match kind {
            StatementKind::System => format!("SYS:{account}"),
            _ => format!("A:{account}"),
        };
        let landing = self.landing.and_then(|l| l.get(account).copied());
        self.row(id.clone(), parent, kind, account, total);
        if let Some(r) = self.last() {
            r.has_children = !by_entity.is_empty();
            r.family = Some(family.to_owned());
            r.account = Some(account.to_owned());
            r.figures.landing = landing;
        }
        for (ei, (sums, mut bus)) in by_entity {
            let entity = self
                .data
                .entities
                .get(ei)
                .map_or(String::new(), |e| e.code.clone());
            let entity_id = format!("{id}:E:{entity}");
            self.row(entity_id.clone(), Some(&id), StatementKind::Entity, &entity, sums);
            if let Some(r) = self.last() {
                r.has_children = !bus.is_empty();
                r.family = Some(family.to_owned());
                r.account = Some(account.to_owned());
                r.entity = Some(entity.clone());
            }
            bus.sort_by_key(|(bi, _)| *bi);
            for (bi, s) in bus {
                let bu = self.data.bus.get(bi).map_or(String::new(), |b| b.code.clone());
                self.row(
                    format!("{entity_id}:B:{bu}"),
                    Some(&entity_id),
                    StatementKind::Bu,
                    &bu,
                    s,
                );
                if let Some(r) = self.last() {
                    r.family = Some(family.to_owned());
                    r.account = Some(account.to_owned());
                    r.entity = Some(entity.clone());
                    r.bu = Some(bu);
                }
            }
        }
        total
    }

    /// A family with its accounts, in chart order. Returns its sums and
    /// its landing (when every account has one).
    fn family(&mut self, family: &str) -> Option<(Sums, Option<i64>)> {
        let mut accounts: Vec<(i32, String)> = self
            .leaves
            .keys()
            .filter(|(f, ..)| f == family)
            .map(|(_, a, ..)| a.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .map(|a| {
                let sort = self
                    .data
                    .settings
                    .accounts
                    .iter()
                    .find(|x| x.code == a)
                    .map_or(i32::MAX, |x| x.sort);
                (sort, a)
            })
            .collect();
        accounts.sort();
        let id = format!("F:{family}");
        let at = self.rows.len();
        self.row(id.clone(), None, StatementKind::Family, family, Sums::default());
        let mut total = Sums::default();
        let mut landing = self.landing.map(|_| 0_i64);
        for (_, account) in accounts {
            let s = self.account(family, &account, Some(&id), StatementKind::Account);
            if s.is_zero() {
                continue;
            }
            total.add(s);
            landing = match (landing, self.landing.and_then(|l| l.get(&account))) {
                (Some(t), Some(v)) => Some(t.saturating_add(*v)),
                (Some(t), None) => Some(t),
                _ => None,
            };
        }
        if total.is_zero() {
            self.rows.truncate(at);
            return None;
        }
        if let Some(r) = self.rows.get_mut(at) {
            r.has_children = true;
            r.family = Some(family.to_owned());
            r.figures = StatementFigures::new(total, self.prior, landing);
        }
        Some((total, landing))
    }
}

pub(crate) struct Lines {
    pub rows: Vec<StatementRow>,
    /// Sums of each family and system line (row id → sums).
    pub by_line: BTreeMap<String, Sums>,
}

/// Rows in presentation order: families, system lines and balances.
pub(crate) fn build(
    data: &Prepared,
    leaves: &Leaves,
    prior: bool,
    landing: Option<&BTreeMap<String, i64>>,
) -> Lines {
    let mut b = Builder {
        data,
        leaves,
        prior,
        landing,
        rows: Vec::new(),
    };
    let mut by_line = BTreeMap::new();
    let mut running = Sums::default();
    let mut running_landing = landing.map(|_| 0_i64);
    let mut members: Vec<String> = Vec::new();
    let add_landing = |acc: Option<i64>, v: Option<i64>| match (acc, v) {
        (Some(a), Some(v)) => Some(a.saturating_add(v)),
        (Some(a), None) => Some(a),
        _ => None,
    };
    for family in FAMILIES {
        if let Some((s, l)) = b.family(family) {
            running.add(s);
            running_landing = add_landing(running_landing, l);
            by_line.insert(format!("F:{family}"), s);
            members.push(format!("F:{family}"));
        }
        if let Some(line) = system_after(family) {
            // The engine keys a system line by its own code as family.
            let s = b.account(line, line, None, StatementKind::System);
            if !s.is_zero() {
                running.add(s);
                running_landing = add_landing(running_landing, landing.and_then(|l| l.get(line).copied()));
                by_line.insert(format!("SYS:{line}"), s);
                members.push(format!("SYS:{line}"));
            }
        }
        if let Some((code, _)) = BALANCES.iter().find(|(_, fs)| fs.last() == Some(&family)) {
            b.row(format!("S:{code}"), None, StatementKind::Subtotal, code, running);
            if let Some(r) = b.last() {
                r.members = members.clone();
                r.figures.landing = running_landing;
            }
            by_line.insert(format!("S:{code}"), running);
        }
    }
    Lines {
        rows: b.rows,
        by_line,
    }
}

/// The line whose variance weighs most in the direction of `variance`.
pub(crate) fn main_driver(by_line: &BTreeMap<String, Sums>, variance: i64) -> Option<(String, i64)> {
    by_line
        .iter()
        .filter(|(id, _)| !id.starts_with("S:"))
        .map(|(id, s)| (id.clone(), s.compare.saturating_sub(s.reference)))
        .filter(|(_, v)| *v != 0 && (*v > 0) == (variance > 0))
        .max_by_key(|(_, v)| v.unsigned_abs())
}

/// Code of a family (`F:X`) or system (`SYS:X`) row id.
pub(crate) fn line_code(id: &str) -> &str {
    id.split_once(':').map_or(id, |(_, c)| c)
}

fn headline(req: &DashboardRequest, net: Sums, by_line: &BTreeMap<String, Sums>) -> Headline {
    let variance = net.compare.saturating_sub(net.reference);
    let key = match variance {
        0 => "dashboard.pnl.headline.inLine",
        v if v > 0 => "dashboard.pnl.headline.above",
        _ => "dashboard.pnl.headline.below",
    };
    let mut m = Headline::new(key)
        .money("result", net.compare)
        .money("variance", variance.saturating_abs())
        .bps(
            "pct",
            variance_bps(net.reference, variance)
                .unwrap_or(0)
                .saturating_abs(),
        )
        .version("reference", &req.reference);
    if let Some((id, _)) = main_driver(by_line, variance) {
        m = m.line("driver", line_code(&id));
        m.key.push_str("Driver");
    }
    m
}

/// Income statement of the dashboard filters (EX-D02).
pub fn pnl_statement(
    data: &Prepared,
    req: &DashboardRequest,
    scope: &Scope,
) -> Result<PnlStatement, AppError> {
    if req.reference == req.compare {
        return Err(invalid("consolidation.errors.versions", req.compare.clone()));
    }
    let prior = prior_version(data, req);
    let (leaves, cube) = leaves(data, req, scope, prior)?;
    let landing = landings(data, req, scope)?;
    let lines = build(data, &leaves, prior.is_some(), landing.as_ref());
    let net = lines.by_line.get("S:NET_RESULT").copied().unwrap_or_default();
    let q = Query::new(
        data,
        &req.query(vec![req.reference.clone(), req.compare.clone()], vec![]),
        scope,
    )?;
    let shifted = prior.map(|_| shifted(req)).transpose()?;
    Ok(PnlStatement {
        currency: cube.currency.clone(),
        reference: req.reference.clone(),
        compare: req.compare.clone(),
        prior: prior.map(str::to_owned),
        prior_from: shifted.as_ref().map(|s| s.0.clone()),
        prior_to: shifted.map(|s| s.1),
        has_landing: landing.is_some(),
        headline: headline(req, net, &lines.by_line),
        rows: lines.rows,
        coverage: cube.coverage.iter().find(|c| c.version == req.compare).cloned(),
        warnings: cube.warnings,
        to_classify: cube.to_classify,
        sources: collect(data, &q),
    })
}
