//! IFRS 16: lease liability and right-of-use asset of the lease contracts.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::{
    bps, detail, month, months_between, part, proposal, valid_date, Basis, Books, Detail, IfrsError,
    Proposal, Settings, Standard, OPENING,
};

/// Right-of-use assets (gross and depreciation), lease liabilities,
/// depreciation, interest and rents.
pub const ROU: &str = "2380";
pub const ROU_DEPRECIATION: &str = "2838";
pub const LIABILITY: &str = "1488";
/// Part of the lease liabilities repaid within twelve months (IAS 1 §69).
pub const CURRENT_LIABILITY: &str = "4489";
pub const DEPRECIATION: &str = "6193";
pub const INTEREST: &str = "6311";
pub const RENT: &str = "6131";

/// How often the rent is paid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Frequency {
    Monthly,
    Quarterly,
    Yearly,
}

impl Frequency {
    pub fn months(self) -> u32 {
        match self {
            Self::Monthly => 1,
            Self::Quarterly => 3,
            Self::Yearly => 12,
        }
    }
}

/// One lease contract of the register.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Lease {
    pub entity: String,
    pub code: String,
    pub label: String,
    /// First day of the lease (AAAA-MM-JJ); its month is the first month.
    pub start: String,
    /// Term in months (a multiple of the payment period).
    pub months: u32,
    /// Rent of each payment period, excluding VAT.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub payment_cents: i64,
    pub frequency: Frequency,
    /// Rent paid at the start of each period (otherwise at its end).
    pub advance: bool,
    /// Incremental borrowing rate (annual, basis points).
    pub rate_bps: u32,
}

/// Figures of one contract for the fiscal year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LeaseFigures {
    pub code: String,
    /// Initial liability, which is also the cost of the right of use.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub liability_opening: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub liability_closing: i64,
    /// Part of the closing liability repaid within twelve months.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub liability_current: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub rou_opening: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub rou_closing: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub interest: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub depreciation: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub payments: i64,
}

pub fn validate(l: &Lease) -> Result<(), IfrsError> {
    let bad = || IfrsError::Lease(l.code.clone());
    if l.entity.trim().is_empty() || l.code.trim().is_empty() {
        return Err(bad());
    }
    if !valid_date(&l.start) {
        return Err(IfrsError::Date(l.start.clone()));
    }
    let k = l.frequency.months();
    if l.months == 0 || l.months > 1_200 || l.months % k != 0 || l.payment_cents <= 0 || l.rate_bps > 10_000 {
        return Err(bad());
    }
    Ok(())
}

/// Schedule of a contract: cumulative amounts after `m` months.
struct Schedule {
    n: usize,
    cost: i64,
    /// Cumulative interest and payments after m months (index 0..=n).
    interest: Vec<i64>,
    paid: Vec<i64>,
}

impl Schedule {
    fn of(l: &Lease) -> Self {
        let n = l.months as usize;
        let k = l.frequency.months() as usize;
        let r = bps(l.rate_bps) / Decimal::from(12);
        let p = Decimal::from(l.payment_cents);
        let at_start = |i: usize| l.advance && i % k == 0;
        let at_end = |i: usize| !l.advance && (i + 1) % k == 0;
        let one = Decimal::ONE + r;
        let mut pv = Decimal::ZERO;
        let mut factor = Decimal::ONE;
        for i in 0..n {
            if at_start(i) {
                pv += p / factor;
            }
            factor *= one;
            if at_end(i) {
                pv += p / factor;
            }
        }
        let cost = part(pv);
        let (mut balance, mut cum) = (pv, Decimal::ZERO);
        let mut interest = vec![0];
        let mut paid = vec![0];
        let mut paid_sum = 0i64;
        for i in 0..n {
            if at_start(i) {
                balance -= p;
                paid_sum += l.payment_cents;
            }
            let x = balance * r;
            cum += x;
            balance += x;
            if at_end(i) {
                balance -= p;
                paid_sum += l.payment_cents;
            }
            interest.push(part(cum));
            paid.push(paid_sum);
        }
        // The liability ends at zero: rounding goes to the last interest.
        if let (Some(last), Some(total)) = (interest.last_mut(), paid.last()) {
            *last = total - cost;
        }
        Self {
            n,
            cost,
            interest,
            paid,
        }
    }
    fn liability(&self, m: usize) -> i64 {
        if m == 0 {
            0
        } else {
            self.cost + self.interest[m] - self.paid[m]
        }
    }
    fn depreciated(&self, m: usize) -> i64 {
        if m >= self.n {
            self.cost
        } else {
            part(Decimal::from(self.cost) * Decimal::from(m as u64) / Decimal::from(self.n as u64))
        }
    }
    fn rou(&self, m: usize) -> i64 {
        if m == 0 || m >= self.n {
            0
        } else {
            self.cost - self.depreciated(m)
        }
    }
}

fn clamp(m: i64, n: usize) -> usize {
    usize::try_from(m.max(0)).unwrap_or(0).min(n)
}

/// Figures of a contract for the fiscal year from `start` to `close`.
pub fn figures(l: &Lease, start: (i32, u32), close: (i32, u32)) -> Result<LeaseFigures, IfrsError> {
    validate(l)?;
    let s = Schedule::of(l);
    let first = month(&l.start)?;
    let mo = clamp(months_between(first, start), s.n);
    let mc = clamp(months_between(first, close) + 1, s.n);
    Ok(LeaseFigures {
        code: l.code.clone(),
        cost: s.cost,
        liability_opening: s.liability(mo),
        liability_closing: s.liability(mc),
        liability_current: if mc == 0 {
            0
        } else {
            s.liability(mc) - s.liability((mc + 12).min(s.n))
        },
        rou_opening: s.rou(mo),
        rou_closing: s.rou(mc),
        interest: s.interest[mc] - s.interest[mo],
        depreciation: s.depreciated(mc) - s.depreciated(mo),
        payments: s.paid[mc] - s.paid[mo],
    })
}

/// Lines of one contract: right of use (gross and depreciation), liability,
/// opening effect, depreciation, interest and cancelled rents.
fn lines(f: &LeaseFigures, out: &mut Vec<(&'static str, i64)>) {
    if f.rou_closing != 0 {
        out.push((ROU, f.cost));
        out.push((ROU_DEPRECIATION, f.rou_closing - f.cost));
    }
    out.push((LIABILITY, f.liability_current - f.liability_closing));
    out.push((CURRENT_LIABILITY, -f.liability_current));
    out.push((OPENING, f.liability_opening - f.rou_opening));
    out.push((DEPRECIATION, f.depreciation));
    out.push((INTEREST, f.interest));
    out.push((RENT, -f.payments));
}

fn details(f: &LeaseFigures, out: &mut Vec<Detail>) {
    let item = Some(f.code.as_str());
    out.push(detail("liabilityClosing", item, f.liability_closing));
    out.push(detail("liabilityCurrent", item, f.liability_current));
    out.push(detail("rouClosing", item, f.rou_closing));
    out.push(detail("interest", item, f.interest));
    out.push(detail("depreciation", item, f.depreciation));
    out.push(detail("rents", item, f.payments));
}

/// The IFRS 16 proposal of an entity: its registered contracts, or an
/// estimate from the rents of 6131 when it has none.
pub(super) fn propose(
    entity: &str,
    leases: &[&Lease],
    books: &Books,
    start: (i32, u32),
    close: (i32, u32),
    settings: &Settings,
) -> Result<Option<Proposal>, IfrsError> {
    let mut out = Vec::new();
    let mut shown = Vec::new();
    let basis = if leases.is_empty() {
        let rents = books.sum(RENT);
        let elapsed = months_between(start, close) + 1;
        if rents <= 0 || elapsed <= 0 {
            return Ok(None);
        }
        let monthly = part(Decimal::from(rents) / Decimal::from(elapsed));
        if monthly <= 0 {
            return Ok(None);
        }
        let synthetic = Lease {
            entity: entity.to_owned(),
            code: RENT.to_owned(),
            label: String::new(),
            start: format!("{:04}-{:02}-01", start.0, start.1),
            months: settings.estimate_months,
            payment_cents: monthly,
            frequency: Frequency::Monthly,
            advance: true,
            rate_bps: settings.estimate_rate_bps,
        };
        let f = figures(&synthetic, start, close)?;
        lines(&f, &mut out);
        details(&f, &mut shown);
        Basis::Estimate
    } else {
        for l in leases {
            let f = figures(l, start, close)?;
            lines(&f, &mut out);
            details(&f, &mut shown);
        }
        Basis::Register
    };
    Ok(proposal(entity, Standard::Ifrs16, basis, out, shown))
}
