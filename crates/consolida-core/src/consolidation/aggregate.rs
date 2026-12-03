//! Step 3 and 7 of ARCHITECTURE §5.2: sums of the ledger by the requested
//! dimensions, and the drill-down from a cell to its source lines.

use std::collections::HashMap;

use super::dataset::{format_period, Prepared};
use super::rows::{Ledger, Line, Query, Row, NONE};
use super::types::{Cell, Dim, DrillLine, DrillResult, Origin, LINE_ALLOCATED, LINE_IC_DIFF};
use super::{MAX_DIMS, MAX_DRILL_LINES};
use crate::error::AppError;

type Key = [u32; MAX_DIMS];

enum Kind {
    Account,
    /// Account index → id in the dictionary (system lines after).
    Mapped(Vec<u32>),
    Entity,
    Bu,
    Period,
    /// BU index → id in the dictionary.
    Axis(Vec<u32>),
}

struct DimKeyer {
    kind: Kind,
    dict: Vec<String>,
}

pub(crate) struct Keyer {
    dims: Vec<DimKeyer>,
    accounts: u32,
    from: i32,
}

fn intern(dict: &mut Vec<String>, index: &mut HashMap<String, u32>, value: &str) -> u32 {
    if let Some(i) = index.get(value) {
        return *i;
    }
    dict.push(value.to_owned());
    let i = (dict.len() - 1) as u32;
    index.insert(value.to_owned(), i);
    i
}

impl Keyer {
    pub fn new(data: &Prepared, q: &Query) -> Self {
        let accounts = data.accounts.len() as u32;
        let dims = q
            .dims
            .iter()
            .map(|d| match d {
                Dim::Account => {
                    let mut dict: Vec<String> = data.accounts.iter().map(|a| a.code.clone()).collect();
                    dict.push(LINE_IC_DIFF.into());
                    dict.push(LINE_ALLOCATED.into());
                    DimKeyer {
                        kind: Kind::Account,
                        dict,
                    }
                }
                Dim::Rubric | Dim::Family => {
                    let mut dict = Vec::new();
                    let mut index = HashMap::new();
                    let ids = data
                        .accounts
                        .iter()
                        .map(|a| {
                            let v = if *d == Dim::Rubric { &a.rubric } else { &a.family };
                            intern(&mut dict, &mut index, v)
                        })
                        .collect();
                    DimKeyer {
                        kind: Kind::Mapped(ids),
                        dict,
                    }
                    .with_system()
                }
                Dim::Entity => DimKeyer {
                    kind: Kind::Entity,
                    dict: data.entities.iter().map(|e| e.code.clone()).collect(),
                },
                Dim::Bu => DimKeyer {
                    kind: Kind::Bu,
                    dict: data.bus.iter().map(|b| b.code.clone()).collect(),
                },
                Dim::Period => DimKeyer {
                    kind: Kind::Period,
                    dict: (q.from..=q.to).map(format_period).collect(),
                },
                Dim::Axis { code } => {
                    let axis = data.settings.axes.iter().find(|a| &a.code == code);
                    let mut dict = Vec::new();
                    let mut index = HashMap::new();
                    let ids = data
                        .bus
                        .iter()
                        .map(|b| {
                            let v = axis
                                .and_then(|a| a.assignments.get(&b.code))
                                .map_or("", String::as_str);
                            intern(&mut dict, &mut index, v)
                        })
                        .collect();
                    DimKeyer {
                        kind: Kind::Axis(ids),
                        dict,
                    }
                }
            })
            .collect();
        Self {
            dims,
            accounts,
            from: q.from,
        }
    }

    fn id(&self, dim: &DimKeyer, r: &Row) -> u32 {
        let line = match r.line {
            Line::Account(a) => a,
            Line::IcDiff => self.accounts,
            Line::Allocated => self.accounts + 1,
        };
        match &dim.kind {
            Kind::Account => line,
            Kind::Mapped(ids) => match r.line {
                Line::Account(a) => ids.get(a as usize).copied().unwrap_or(0),
                // System ids follow the account values (see `with_system`).
                Line::IcDiff => (dim.dict.len() - 2) as u32,
                Line::Allocated => (dim.dict.len() - 1) as u32,
            },
            Kind::Entity => r.entity,
            Kind::Bu => r.bu,
            Kind::Period => (r.period - self.from) as u32,
            Kind::Axis(ids) => ids.get(r.bu as usize).copied().unwrap_or(0),
        }
    }

    pub fn key(&self, r: &Row) -> Key {
        let mut k = [0u32; MAX_DIMS];
        for (slot, dim) in k.iter_mut().zip(&self.dims) {
            *slot = self.id(dim, r);
        }
        k
    }

    pub fn labels(&self, k: &Key) -> Vec<String> {
        self.dims
            .iter()
            .zip(k.iter())
            .map(|(d, id)| d.dict.get(*id as usize).cloned().unwrap_or_default())
            .collect()
    }

    /// Key of a cell from its labels (`None` if a value is unknown).
    pub fn parse(&self, labels: &[String]) -> Option<Key> {
        let mut k = [0u32; MAX_DIMS];
        for ((slot, dim), label) in k.iter_mut().zip(&self.dims).zip(labels) {
            *slot = dim.dict.iter().position(|v| v == label)? as u32;
        }
        Some(k)
    }
}

impl DimKeyer {
    fn with_system(mut self) -> Self {
        // Always appended last, even if an account family has the same
        // text, so that ids `len-2` and `len-1` are the system lines.
        self.dict.push(LINE_IC_DIFF.into());
        self.dict.push(LINE_ALLOCATED.into());
        self
    }
}

/// Above this many slots, sums go to a hash map instead of a dense array.
const DENSE_LIMIT: usize = 4_000_000;

pub(crate) fn cells(data: &Prepared, q: &Query, ledger: &Ledger) -> Result<Vec<Cell>, AppError> {
    let keyer = Keyer::new(data, q);
    let n = q.versions.len();
    // Dense path: one slot per combination of dimension values.
    let radix: Vec<usize> = keyer.dims.iter().map(|d| d.dict.len().max(1)).collect();
    let slots = radix.iter().try_fold(n, |acc, r| acc.checked_mul(*r));
    if let Some(slots) = slots.filter(|s| *s <= DENSE_LIMIT) {
        let combos = slots / n.max(1);
        let mut sums = vec![0i64; slots];
        let mut touched = vec![false; combos];
        for r in &ledger.rows {
            let k = keyer.key(r);
            let mut index = 0usize;
            for (id, size) in k.iter().zip(&radix) {
                index = index * size + (*id as usize).min(size - 1);
            }
            if let (Some(t), Some(v)) = (touched.get_mut(index), sums.get_mut(index * n + r.version)) {
                *t = true;
                *v += r.cents;
            }
        }
        let mut cells = Vec::new();
        for (index, _) in touched.iter().enumerate().filter(|(_, t)| **t) {
            let mut k = [0u32; MAX_DIMS];
            let mut rest = index;
            for (slot, size) in k.iter_mut().take(radix.len()).zip(&radix).rev() {
                *slot = (rest % size) as u32;
                rest /= size;
            }
            cells.push(Cell {
                key: keyer.labels(&k),
                values: sums
                    .get(index * n..index * n + n)
                    .map(<[i64]>::to_vec)
                    .unwrap_or_default(),
            });
        }
        cells.sort_by(|a, b| a.key.cmp(&b.key));
        return Ok(cells);
    }
    let mut sums: HashMap<Key, Vec<i64>> = HashMap::new();
    for r in &ledger.rows {
        let values = sums.entry(keyer.key(r)).or_insert_with(|| vec![0; n]);
        if let Some(v) = values.get_mut(r.version) {
            *v += r.cents;
        }
    }
    let mut cells: Vec<Cell> = sums
        .into_iter()
        .map(|(k, values)| Cell {
            key: keyer.labels(&k),
            values,
        })
        .collect();
    cells.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(cells)
}

pub(crate) fn totals(q: &Query, ledger: &Ledger) -> Vec<i64> {
    let mut t = vec![0i64; q.versions.len()];
    for r in &ledger.rows {
        if let Some(v) = t.get_mut(r.version) {
            *v += r.cents;
        }
    }
    t
}

fn line_code(data: &Prepared, line: Line) -> String {
    match line {
        Line::Account(a) => data.account_line(a).to_owned(),
        Line::IcDiff => LINE_IC_DIFF.into(),
        Line::Allocated => LINE_ALLOCATED.into(),
    }
}

pub(crate) fn drill(
    data: &Prepared,
    q: &Query,
    ledger: &Ledger,
    version: usize,
    labels: &[String],
) -> DrillResult {
    let keyer = Keyer::new(data, q);
    let Some(target) = keyer.parse(labels) else {
        return DrillResult {
            total: 0,
            count: 0,
            lines: Vec::new(),
        };
    };
    let mut matching: Vec<&Row> = ledger
        .rows
        .iter()
        .filter(|r| r.version == version && keyer.key(r) == target)
        .collect();
    let total = matching.iter().map(|r| r.cents).sum();
    let count = matching.len() as u32;
    matching.sort_by_key(|r| std::cmp::Reverse(r.cents.unsigned_abs()));
    let code = |e: u32| {
        data.entities
            .get(e as usize)
            .map_or_else(String::new, |x| x.code.clone())
    };
    let lines = matching
        .into_iter()
        .take(MAX_DRILL_LINES)
        .map(|r| {
            let fact = (r.fact != NONE)
                .then(|| data.facts.get(r.fact as usize))
                .flatten()
                .and_then(|f| data.sources.get(f.src as usize).map(|s| (f, s)));
            DrillLine {
                origin: r.origin,
                entity: code(r.entity),
                bu: data
                    .bus
                    .get(r.bu as usize)
                    .map_or_else(String::new, |b| b.code.clone()),
                line: line_code(data, r.line),
                period: format_period(r.period),
                cents: r.cents,
                source_cents: fact.filter(|_| r.origin == Origin::Fact).map(|(f, _)| f.cents),
                fact: fact.map(|(_, s)| s.id),
                batch: fact.map(|(_, s)| s.batch),
                row: fact.map(|(_, s)| s.data.row),
                source_code: fact.map_or_else(String::new, |(_, s)| s.data.source_code.clone()),
                source_label: fact.map_or_else(String::new, |(_, s)| s.data.source_label.clone()),
                partner: r.partner.map(code),
                fx: (r.fx != NONE)
                    .then(|| ledger.fx.get(r.fx as usize).cloned())
                    .flatten(),
                key: (r.key != NONE)
                    .then(|| {
                        data.settings
                            .allocation_keys
                            .get(r.key as usize)
                            .map(|k| k.code.clone())
                    })
                    .flatten(),
            }
        })
        .collect();
    DrillResult { total, count, lines }
}
