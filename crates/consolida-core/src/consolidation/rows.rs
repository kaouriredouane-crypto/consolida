//! Steps 1–5 of ARCHITECTURE §5.2: the validated query, then the ledger of
//! signed rows (facts converted, eliminations, reclassifications of the
//! reciprocity gap, allocations) from which every figure is summed.

use std::collections::HashMap;

use rust_decimal::Decimal;

use super::dataset::{format_period, parse_period, Prepared, NO_ACCOUNT};
use super::fx::{convert, Lookup};
use super::types::{
    AllocationStep, ConsolidationMode, ConsolidationRequest, Dim, EngineWarning, FxRef, Origin, Perimeter,
    ReciprocityRow, ToClassify,
};
use super::{allocate, eliminate, invalid, MAX_DIMS, MAX_MONTHS, MAX_VERSIONS};
use crate::error::AppError;
use crate::security::permissions::Scope;

pub(crate) const NONE: u32 = u32::MAX;

/// A validated request, with codes resolved to indexes.
#[derive(Debug, Clone)]
pub(crate) struct Query {
    pub from: i32,
    pub to: i32,
    /// Indexes of the requested versions, in request order.
    pub versions: Vec<u16>,
    pub version_codes: Vec<String>,
    pub mode: ConsolidationMode,
    pub allocation: bool,
    pub dims: Vec<Dim>,
    /// BU index → in the perimeter (and visible to the user).
    pub bu_in: Vec<bool>,
    /// Allocations are computed month by month when cells are by month.
    pub by_period: bool,
    /// Months added to `from..=to` to read each version (request order):
    /// a row of version `i` read on month `m` is reported on `m - shifts[i]`.
    pub shifts: Vec<i32>,
}

impl Query {
    pub fn new(data: &Prepared, req: &ConsolidationRequest, scope: &Scope) -> Result<Self, AppError> {
        let from = parse_period(&req.from)
            .ok_or_else(|| invalid("consolidation.errors.period", req.from.clone()))?;
        let to =
            parse_period(&req.to).ok_or_else(|| invalid("consolidation.errors.period", req.to.clone()))?;
        if to < from || to - from >= MAX_MONTHS {
            return Err(invalid(
                "consolidation.errors.range",
                format!("{}..{}", req.from, req.to),
            ));
        }
        if req.versions.is_empty() || req.versions.len() > MAX_VERSIONS {
            return Err(invalid(
                "consolidation.errors.versions",
                req.versions.len().to_string(),
            ));
        }
        let mut versions = Vec::with_capacity(req.versions.len());
        for code in &req.versions {
            let v = *data
                .version_ix
                .get(code)
                .ok_or_else(|| invalid("consolidation.errors.version", code.clone()))?;
            if versions.contains(&v) {
                return Err(invalid("consolidation.errors.versions", code.clone()));
            }
            versions.push(v);
        }
        if req.dims.len() > MAX_DIMS {
            return Err(invalid("consolidation.errors.dims", req.dims.len().to_string()));
        }
        for (i, d) in req.dims.iter().enumerate() {
            if req.dims[..i].contains(d) {
                return Err(invalid("consolidation.errors.dims", format!("{d:?}")));
            }
            if let Dim::Axis { code } = d {
                if !data.settings.axes.iter().any(|a| &a.code == code) {
                    return Err(invalid("consolidation.errors.axis", code.clone()));
                }
            }
        }
        let bu_in = perimeter_mask(data, &req.perimeter, scope)?;
        let shifts = version_shifts(data, &req.versions, req.align_to.as_deref());
        Ok(Self {
            from,
            to,
            versions,
            version_codes: req.versions.clone(),
            mode: req.mode,
            allocation: req.allocation,
            dims: req.dims.clone(),
            bu_in,
            by_period: req.dims.contains(&Dim::Period),
            shifts,
        })
    }

    /// Months added to the requested months to read a version (by index).
    pub fn shift_of(&self, version: u16) -> i32 {
        self.versions
            .iter()
            .position(|v| *v == version)
            .and_then(|i| self.shifts.get(i).copied())
            .unwrap_or(0)
    }

    /// Real months of a version for requested months.
    pub fn window(&self, version: u16, months: (i32, i32)) -> (i32, i32) {
        let s = self.shift_of(version);
        (months.0 + s, months.1 + s)
    }

    /// Position of a version in the request.
    pub fn version_index(&self, code: &str) -> Option<usize> {
        self.version_codes.iter().position(|c| c == code)
    }

    pub fn period_codes(&self) -> Vec<String> {
        (self.from..=self.to).map(format_period).collect()
    }

    /// Same query on every BU (allocation base, ARCHITECTURE §5.2 step 5).
    pub fn whole_holding(&self, data: &Prepared) -> Self {
        Self {
            bu_in: vec![true; data.bus.len()],
            ..self.clone()
        }
    }

    pub fn covers_all(&self) -> bool {
        self.bu_in.iter().all(|b| *b)
    }
}

/// Shift of each version (months): 12 per fiscal year between it and the
/// version the months belong to; 0 without alignment.
fn version_shifts(data: &Prepared, versions: &[String], align_to: Option<&str>) -> Vec<i32> {
    let year = |code: &str| {
        data.settings
            .versions
            .iter()
            .find(|v| v.code == code)
            .map(|v| v.fiscal_year)
    };
    let anchor = align_to.and_then(year);
    versions
        .iter()
        .map(|code| match (anchor, year(code)) {
            (Some(a), Some(y)) => y.saturating_sub(a).saturating_mul(12),
            _ => 0,
        })
        .collect()
}

fn perimeter_mask(data: &Prepared, p: &Perimeter, scope: &Scope) -> Result<Vec<bool>, AppError> {
    let entity_of = |i: usize| -> &str {
        data.bu_entity
            .get(i)
            .and_then(|e| data.entities.get(*e as usize))
            .map_or("", |e| e.code.as_str())
    };
    let check_entities = |codes: &[String]| -> Result<(), AppError> {
        match codes.iter().find(|c| !data.entity_ix.contains_key(*c)) {
            Some(c) => Err(invalid("consolidation.errors.entity", c.clone())),
            None => Ok(()),
        }
    };
    let selected: Vec<bool> = match p {
        Perimeter::Holding => vec![true; data.bus.len()],
        Perimeter::Entities { codes } => {
            check_entities(codes)?;
            (0..data.bus.len())
                .map(|i| codes.iter().any(|c| c == entity_of(i)))
                .collect()
        }
        Perimeter::Bus { codes } => {
            if let Some(c) = codes.iter().find(|c| !data.bu_ix.contains_key(*c)) {
                return Err(invalid("consolidation.errors.bu", c.clone()));
            }
            data.bus.iter().map(|b| codes.contains(&b.code)).collect()
        }
        Perimeter::Group { code } => {
            let g = data
                .settings
                .groups
                .iter()
                .find(|g| &g.code == code)
                .ok_or_else(|| invalid("consolidation.errors.group", code.clone()))?;
            (0..data.bus.len())
                .map(|i| g.members.iter().any(|m| m == entity_of(i)))
                .collect()
        }
        Perimeter::Axis { axis, value } => {
            let a = data
                .settings
                .axes
                .iter()
                .find(|a| &a.code == axis)
                .ok_or_else(|| invalid("consolidation.errors.axis", axis.clone()))?;
            data.bus
                .iter()
                .map(|b| a.assignments.get(&b.code) == Some(value))
                .collect()
        }
    };
    Ok(selected
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            s && data
                .bus
                .get(i)
                .is_some_and(|b| scope.covers_bu(entity_of(i), &b.code))
        })
        .collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Line {
    Account(u32),
    IcDiff,
    Allocated,
}

/// A signed amount of the ledger (impact on the result, consolidation
/// currency).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Row {
    /// Position of the version in the query.
    pub version: usize,
    pub entity: u32,
    pub bu: u32,
    pub line: Line,
    pub period: i32,
    pub cents: i64,
    pub origin: Origin,
    /// Source fact (index in `Prepared::facts`), or `NONE`.
    pub fact: u32,
    /// Index in `Ledger::fx`, or `NONE`.
    pub fx: u32,
    pub partner: Option<u32>,
    /// Allocation key index, or `NONE`.
    pub key: u32,
    /// Nature of the account (income), cached for the hot loops.
    pub income: bool,
}

impl Row {
    pub fn is_income(&self, _data: &Prepared) -> bool {
        matches!(self.line, Line::Account(_)) && self.income
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Ledger {
    pub rows: Vec<Row>,
    pub fx: Vec<FxRef>,
    pub reciprocity: Vec<ReciprocityRow>,
    pub allocations: Vec<AllocationStep>,
    pub warnings: Vec<EngineWarning>,
    pub to_classify: ToClassify,
}

impl Ledger {
    pub fn build(data: &Prepared, q: &Query) -> Self {
        let mut ledger = Self::base(data, q);
        if q.mode == ConsolidationMode::Consolidated {
            ledger.reciprocity = eliminate::run(data, q, &mut ledger.rows);
        }
        if q.allocation {
            let full;
            let base = if q.covers_all() {
                &ledger
            } else {
                let whole = q.whole_holding(data);
                let mut l = Self::base(data, &whole);
                if q.mode == ConsolidationMode::Consolidated {
                    eliminate::run(data, &whole, &mut l.rows);
                }
                full = l;
                &full
            };
            let (steps, rows, warnings) = allocate::run(data, q, &base.rows);
            ledger
                .rows
                .extend(rows.into_iter().filter(|r| q.bu_in[r.bu as usize]));
            ledger.allocations = steps;
            for w in warnings {
                if !ledger.warnings.contains(&w) {
                    ledger.warnings.push(w);
                }
            }
        }
        ledger
    }

    /// Step 1–2: facts of the perimeter, converted to the consolidation
    /// currency with the rate type of their version.
    fn base(data: &Prepared, q: &Query) -> Self {
        let mut ledger = Self::default();
        let mut fx_ix: HashMap<(u32, i32, u16), Option<(Decimal, u32)>> = HashMap::new();
        let scope_dates: Vec<(i32, i32)> = data
            .entities
            .iter()
            .map(|e| {
                (
                    e.in_scope_from
                        .as_deref()
                        .and_then(parse_period)
                        .unwrap_or(i32::MIN),
                    e.in_scope_to
                        .as_deref()
                        .and_then(parse_period)
                        .unwrap_or(i32::MAX),
                )
            })
            .collect();
        for (vpos, &v) in q.versions.iter().enumerate() {
            let rate_type = data
                .versions
                .get(v as usize)
                .map_or("AVG", |x| x.rate_type.as_str());
            let shift = q.shifts.get(vpos).copied().unwrap_or(0);
            let (start, facts) = data.slice(v, q.from + shift, q.to + shift);
            for (offset, f) in facts.iter().enumerate() {
                if !q.bu_in.get(f.bu as usize).copied().unwrap_or(false) {
                    continue;
                }
                let (lo, hi) = scope_dates
                    .get(f.entity as usize)
                    .copied()
                    .unwrap_or((i32::MIN, i32::MAX));
                if f.period < lo || f.period > hi {
                    continue;
                }
                if f.account == NO_ACCOUNT {
                    ledger.to_classify.lines += 1;
                    ledger.to_classify.cents += f.cents;
                    continue;
                }
                let conv = *fx_ix.entry((f.entity, f.period, v)).or_insert_with(|| {
                    let currency = data
                        .entities
                        .get(f.entity as usize)
                        .map_or(data.currency.as_str(), |e| e.currency.as_str());
                    lookup(data, &mut ledger, currency, rate_type, f.period)
                });
                let Some((rate, fx)) = conv else { continue };
                let amount = convert(f.cents, rate);
                let income = data.accounts.get(f.account as usize).is_some_and(|a| a.income);
                // Index of the fact in the sorted vector (for the drill).
                let index = start + offset;
                ledger.rows.push(Row {
                    version: vpos,
                    entity: f.entity,
                    bu: f.bu,
                    line: Line::Account(f.account),
                    period: f.period - shift,
                    cents: if income { amount } else { -amount },
                    origin: Origin::Fact,
                    fact: index as u32,
                    fx,
                    partner: f.partner,
                    key: NONE,
                    income,
                });
            }
        }
        ledger
    }
}

fn lookup(
    data: &Prepared,
    ledger: &mut Ledger,
    currency: &str,
    rate_type: &str,
    period: i32,
) -> Option<(Decimal, u32)> {
    let to = data.currency.as_str();
    if currency == to {
        return Some((Decimal::ONE, NONE));
    }
    match data.rates.lookup(currency, to, rate_type, period) {
        Lookup::Found {
            rate,
            period: used,
            exact,
        } => {
            if !exact {
                let w = EngineWarning::RateFallback {
                    from: currency.to_owned(),
                    to: to.to_owned(),
                    rate_type: rate_type.to_owned(),
                    period: format_period(period),
                    used_period: format_period(used),
                };
                if !ledger.warnings.contains(&w) {
                    ledger.warnings.push(w);
                }
            }
            ledger.fx.push(FxRef {
                from: currency.to_owned(),
                to: to.to_owned(),
                rate_type: rate_type.to_owned(),
                period: format_period(used),
                rate: rate.normalize().to_string(),
            });
            Some((rate, (ledger.fx.len() - 1) as u32))
        }
        Lookup::Missing => {
            let w = EngineWarning::RateMissing {
                from: currency.to_owned(),
                to: to.to_owned(),
                rate_type: rate_type.to_owned(),
                period: format_period(period),
            };
            if !ledger.warnings.contains(&w) {
                ledger.warnings.push(w);
            }
            None
        }
    }
}
