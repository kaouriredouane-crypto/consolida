//! Figures read by the KPI formulas (`formula::Figures`) on a group of BUs
//! (the perimeter, or the entities of one sector): statement amounts by
//! family, account, account group and balance, and activity drivers. Amounts
//! are returned in currency units, drivers in their own units.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};

use rust_decimal::Decimal;

use super::super::dataset::Prepared;
use super::super::formula::{Figures, Frame, Selector, Slot};
use super::kpi_library::DEFAULT_GROUPS;
use super::summary::{line_id, line_value};

/// Families whose amounts are charges: `FAM` returns them as positive
/// amounts. `FINANCIAL` and `NON_RECURRING` stay signed.
const CHARGE_FAMILIES: [&str; 7] = [
    "PURCHASES",
    "EXTERNAL",
    "TAXES",
    "PERSONNEL",
    "DEPRECIATION",
    "OTHER_EXPENSES",
    "INCOME_TAX",
];

/// A statement amount of one BU and one month, for the reference, the
/// compared version and the previous year (cents).
#[derive(Debug, Clone)]
pub(super) struct Entry {
    pub bu: u32,
    pub family: String,
    pub account: String,
    pub cents: [i64; 3],
}

/// Statement amounts by month (prior-year amounts at their own months).
pub(super) type Book = BTreeMap<i32, Vec<Entry>>;

/// Values already read: (input, slot, from, to).
type Cache = RefCell<HashMap<(String, usize, i32, i32), Option<Decimal>>>;

fn slot_index(slot: Slot) -> usize {
    match slot {
        Slot::Reference => 0,
        Slot::Compare => 1,
        Slot::Prior => 2,
    }
}

/// The chart of accounts as the formulas read it.
pub(super) struct Chart<'a> {
    parent: HashMap<&'a str, &'a str>,
    charge: HashMap<&'a str, bool>,
    groups: HashMap<String, Vec<String>>,
}

impl<'a> Chart<'a> {
    pub fn new(data: &'a Prepared) -> Self {
        let accounts = &data.settings.accounts;
        let mut groups: HashMap<String, Vec<String>> = DEFAULT_GROUPS
            .iter()
            .map(|g| {
                (
                    g.code.to_owned(),
                    g.members.iter().map(|m| (*m).to_owned()).collect(),
                )
            })
            .collect();
        for g in &data.settings.kpi_groups {
            groups.insert(g.code.clone(), g.members.clone());
        }
        Chart {
            parent: accounts
                .iter()
                .filter_map(|a| a.parent.as_deref().map(|p| (a.code.as_str(), p)))
                .collect(),
            charge: accounts
                .iter()
                .map(|a| (a.code.as_str(), a.nature == "CHARGE"))
                .collect(),
            groups,
        }
    }

    /// `61*`: every account starting with `61`; `6136`: that account and
    /// the accounts below it in the chart.
    fn matches(&self, member: &str, account: &str) -> bool {
        if let Some(prefix) = member.strip_suffix('*') {
            return !prefix.is_empty() && account.starts_with(prefix);
        }
        let mut current = account;
        for _ in 0..8 {
            if current == member {
                return true;
            }
            match self.parent.get(current) {
                Some(p) => current = p,
                None => return false,
            }
        }
        false
    }

    /// Amount positive for its nature (charges as positive amounts).
    fn natural(&self, family: &str, account: &str, cents: i64) -> i64 {
        let charge = self
            .charge
            .get(account)
            .copied()
            .unwrap_or_else(|| CHARGE_FAMILIES.contains(&family));
        if charge {
            cents.saturating_neg()
        } else {
            cents
        }
    }

    fn in_group(&self, group: &str, family: &str, account: &str) -> bool {
        self.groups.get(group).is_some_and(|members| {
            members.iter().any(|m| match m.strip_prefix("FAM:") {
                Some(f) => family == f,
                None => !super::summary::is_system(family) && self.matches(m, account),
            })
        })
    }
}

/// Amounts of one family and account of the group in one month (BUs
/// summed), for the three slots; `support`: the part of the support BUs.
struct Agg {
    family: String,
    account: String,
    line: String,
    cents: [i64; 3],
    support: [i64; 3],
}

/// Monthly driver quantities (hundredths) of one BU, by driver and version.
type DriverMonths = HashMap<(u32, u16), Vec<BTreeMap<i32, i64>>>;

/// Figures of one group of BUs.
pub(super) struct GroupFigures<'a> {
    data: &'a Prepared,
    chart: &'a Chart<'a>,
    months: BTreeMap<i32, Vec<Agg>>,
    drivers: DriverMonths,
    /// Version of each slot (`None`: no previous year requested).
    versions: [Option<u16>; 3],
    cache: Cache,
}

impl<'a> GroupFigures<'a> {
    pub fn new(
        data: &'a Prepared,
        chart: &'a Chart<'a>,
        book: &Book,
        bus: &HashSet<u32>,
        versions: [Option<u16>; 3],
        shifts: [i32; 3],
    ) -> Self {
        let support: HashSet<u32> = bus
            .iter()
            .copied()
            .filter(|b| data.bus.get(*b as usize).is_some_and(|u| u.role == "SUPPORT"))
            .collect();
        let mut months: BTreeMap<i32, Vec<Agg>> = BTreeMap::new();
        for (m, entries) in book {
            let mut by_line: HashMap<(&str, &str), usize> = HashMap::new();
            let out = months.entry(*m).or_default();
            for e in entries.iter().filter(|e| bus.contains(&e.bu)) {
                let i = *by_line
                    .entry((e.family.as_str(), e.account.as_str()))
                    .or_insert_with(|| {
                        out.push(Agg {
                            family: e.family.clone(),
                            account: e.account.clone(),
                            line: line_id(&e.family, &e.account),
                            cents: [0; 3],
                            support: [0; 3],
                        });
                        out.len() - 1
                    });
                if let Some(agg) = out.get_mut(i) {
                    let is_support = support.contains(&e.bu);
                    for k in 0..3 {
                        agg.cents[k] = agg.cents[k].saturating_add(e.cents[k]);
                        if is_support {
                            agg.support[k] = agg.support[k].saturating_add(e.cents[k]);
                        }
                    }
                }
            }
        }
        // Driver facts of the group, by driver and version, one series per BU.
        let wanted: Vec<u16> = versions.iter().flatten().copied().collect();
        let mut per_bu: HashMap<(u32, u16, u32), BTreeMap<i32, i64>> = HashMap::new();
        for f in data
            .drivers
            .iter()
            .filter(|f| wanted.contains(&f.version) && bus.contains(&f.bu))
        {
            // Months of the reference or compared version as read (aligned).
            let shift = versions
                .iter()
                .take(2)
                .position(|v| *v == Some(f.version))
                .and_then(|k| shifts.get(k).copied())
                .unwrap_or(0);
            let v = per_bu
                .entry((f.driver, f.version, f.bu))
                .or_default()
                .entry(f.period - shift)
                .or_default();
            *v += f.value;
        }
        let mut drivers: DriverMonths = HashMap::new();
        for ((d, v, _), series) in per_bu {
            drivers.entry((d, v)).or_default().push(series);
        }
        GroupFigures {
            data,
            chart,
            months,
            drivers,
            versions,
            cache: RefCell::new(HashMap::new()),
        }
    }

    /// Whether the driver has data for this group in the reference or the
    /// compared version.
    pub fn has_driver(&self, code: &str) -> bool {
        let Some(&d) = self.data.driver_ix.get(code) else {
            return false;
        };
        self.versions.iter().take(2).flatten().any(|v| {
            self.drivers
                .get(&(d, *v))
                .is_some_and(|all| all.iter().any(|s| s.values().any(|x| *x != 0)))
        })
    }

    fn aggs(&self, frame: &Frame) -> impl Iterator<Item = &Agg> {
        self.months
            .range(frame.from..=frame.to)
            .flat_map(|(_, v)| v.iter())
    }

    fn lines(&self, frame: &Frame, support_only: bool) -> BTreeMap<&str, i64> {
        let i = slot_index(frame.slot);
        let mut lines: BTreeMap<&str, i64> = BTreeMap::new();
        for a in self.aggs(frame) {
            let c = if support_only { a.support[i] } else { a.cents[i] };
            let v = lines.entry(a.line.as_str()).or_default();
            *v = v.saturating_add(c);
        }
        lines
    }

    fn cents(&self, sel: &Selector, frame: &Frame) -> i64 {
        let i = slot_index(frame.slot);
        let sum =
            |f: &dyn Fn(&Agg) -> Option<i64>| self.aggs(frame).filter_map(f).fold(0i64, i64::saturating_add);
        let natural = |a: &Agg| self.chart.natural(&a.family, &a.account, a.cents[i]);
        match sel {
            Selector::Family(f) => {
                let v = sum(&|a| (a.family == *f).then_some(a.cents[i]));
                if CHARGE_FAMILIES.contains(&f.as_str()) {
                    v.saturating_neg()
                } else {
                    v
                }
            }
            Selector::Account(code) => sum(&|a| {
                (!super::summary::is_system(&a.family) && self.chart.matches(code, &a.account))
                    .then(|| natural(a))
            }),
            Selector::Group(code) => sum(&|a| {
                self.chart
                    .in_group(code, &a.family, &a.account)
                    .then(|| natural(a))
            }),
            Selector::Balance(b) => {
                let l = self.lines(frame, b == "SUPPORT_CHARGES");
                let get = |id: &str| l.get(id).copied().unwrap_or(0);
                let owned: BTreeMap<String, i64> = l.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect();
                let income = get("F:REVENUE").saturating_add(get("F:OTHER_INCOME"));
                match b.as_str() {
                    "INCOME" => income,
                    "CHARGES" | "SUPPORT_CHARGES" => {
                        income.saturating_sub(line_value(&owned, "S:NET_RESULT"))
                    }
                    // Revenue less the purchases consumed: the other
                    // operating income (grants, write-backs, own work
                    // capitalised) is not part of the gross margin.
                    "GROSS_MARGIN" => get("F:REVENUE").saturating_add(get("F:PURCHASES")),
                    other => line_value(&owned, &format!("S:{other}")),
                }
            }
            Selector::Driver(_) => 0,
        }
    }

    /// Quantity of a driver over the months (hundredths), with the
    /// aggregation of the driver, summed over the BUs.
    fn quantity(&self, d: u32, v: u16, from: i32, to: i32) -> Decimal {
        let agg = self.data.driver_agg.get(d as usize).map_or("SUM", String::as_str);
        let Some(series) = self.drivers.get(&(d, v)) else {
            return Decimal::ZERO;
        };
        series
            .iter()
            .map(|s| {
                let mut n = 0i64;
                let mut total = 0i64;
                let mut last = None;
                for (_, x) in s.range(from..=to) {
                    n += 1;
                    total = total.saturating_add(*x);
                    last = Some(*x);
                }
                if n == 0 {
                    return Decimal::ZERO;
                }
                match agg {
                    "AVG" => Decimal::from(total)
                        .checked_div(Decimal::from(n))
                        .unwrap_or(Decimal::ZERO),
                    "LAST" => Decimal::from(last.unwrap_or(0)),
                    _ => Decimal::from(total),
                }
                .max(Decimal::ZERO)
            })
            .sum()
    }

    fn cached(&self, key: String, frame: &Frame, f: impl FnOnce() -> Option<Decimal>) -> Option<Decimal> {
        let k = (key, slot_index(frame.slot), frame.from, frame.to);
        if let Some(v) = self.cache.borrow().get(&k) {
            return *v;
        }
        let v = f();
        self.cache.borrow_mut().insert(k, v);
        v
    }
}

impl Figures for GroupFigures<'_> {
    fn amount(&self, sel: &Selector, frame: &Frame) -> Option<Decimal> {
        self.versions[slot_index(frame.slot)]?;
        self.cached(sel.input(), frame, || {
            Some(Decimal::new(self.cents(sel, frame), 2))
        })
    }

    fn driver(&self, code: &str, frame: &Frame) -> Option<Decimal> {
        let v = self.versions[slot_index(frame.slot)]?;
        let d = *self.data.driver_ix.get(code)?;
        self.cached(format!("D:{code}"), frame, || {
            self.quantity(d, v, frame.from, frame.to)
                .checked_div(Decimal::ONE_HUNDRED)
        })
    }
}
