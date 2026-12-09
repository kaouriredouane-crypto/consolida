//! Fixed assets (v1.7.0): the register of an entity's assets and their
//! depreciation plans under the CGNC.
//!
//! - **Linear**: the cost is spread over the calendar days of the useful
//!   life, from the day the asset is put in service (prorata temporis to
//!   the day); the cumulated depreciation at a date is
//!   `cost × days elapsed ÷ days of the life`, rounded to the cent.
//! - **Declining** (Moroccan tax coefficients: 1.5 for 3 or 4 years, 2 for
//!   5 or 6 years, 3 beyond): rate = coefficient ÷ years, applied to the
//!   net book value of each fiscal year; the first annuity runs from the
//!   month of acquisition to the end of the fiscal year; the plan switches
//!   to linear once the net value ÷ remaining years exceeds the declining
//!   annuity; the last annuity takes the remaining value.
//! - **None**: land, financial assets.
//!
//! A disposal stops the depreciation: on its day (linear) or at the end of
//! its month (declining).

pub mod investment;

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

/// Depreciation method of an asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "AssetMethod"))]
pub enum Method {
    Linear,
    Declining,
    None,
}

/// One asset of the register.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Asset {
    pub entity: String,
    /// Code of the asset in the entity's register.
    pub code: String,
    pub label: String,
    /// CGNC account of class 2 (`2332`).
    pub account: String,
    /// Day put in service, `AAAA-MM-JJ`.
    pub in_service: String,
    /// Gross value (cents).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cost: i64,
    /// Useful life in months.
    pub life_months: i32,
    pub method: Method,
    /// Day of disposal, `AAAA-MM-JJ`.
    pub disposal_date: Option<String>,
    /// Disposal price (cents).
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub disposal_price: Option<i64>,
}

/// Longest useful life accepted (100 years).
pub const MAX_LIFE_MONTHS: i32 = 1_200;
/// Largest gross value accepted (10 000 billion MAD).
pub const MAX_COST: i64 = 1_000_000_000_000_000;

impl Asset {
    /// Checks the fields; the i18n key of the first fault.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.code.trim().is_empty() || self.code.chars().count() > 40 {
            return Err("assets.errors.code");
        }
        if self.label.trim().is_empty() || self.label.chars().count() > 200 {
            return Err("assets.errors.label");
        }
        if rubric(&self.account).is_none() {
            return Err("assets.errors.account");
        }
        let start = day(&self.in_service).ok_or("assets.errors.inService")?;
        if !(1..=MAX_COST).contains(&self.cost) {
            return Err("assets.errors.cost");
        }
        match self.method {
            Method::None => {}
            Method::Linear => {
                if !(1..=MAX_LIFE_MONTHS).contains(&self.life_months) {
                    return Err("assets.errors.life");
                }
            }
            Method::Declining => {
                if self.life_months % 12 != 0 || coefficient(self.life_months / 12).is_none() {
                    return Err("assets.errors.declining");
                }
            }
        }
        if self.method != Method::None && depreciation_account(&self.account).is_none() {
            return Err("assets.errors.notDepreciable");
        }
        match (&self.disposal_date, self.disposal_price) {
            (None, None) => {}
            (Some(d), price) => {
                let end = day(d).ok_or("assets.errors.disposalDate")?;
                if end < start {
                    return Err("assets.errors.disposalDate");
                }
                if price.is_some_and(|p| !(0..=MAX_COST).contains(&p)) {
                    return Err("assets.errors.disposalPrice");
                }
            }
            (None, Some(_)) => return Err("assets.errors.disposalDate"),
        }
        Ok(())
    }

    fn start(&self) -> i64 {
        day(&self.in_service).unwrap_or(0)
    }

    fn disposal(&self) -> Option<i64> {
        self.disposal_date.as_deref().and_then(day)
    }

    /// Disposed of on or before `day`.
    pub fn disposed_by(&self, at: i64) -> bool {
        self.disposal().is_some_and(|d| d <= at)
    }

    /// In the register on `day`: put in service and not yet disposed of.
    pub fn held_on(&self, at: i64) -> bool {
        self.start() <= at && !self.disposed_by(at)
    }
}

/// Rubric of a class-2 account: its first three digits (`233`).
pub fn rubric(account: &str) -> Option<String> {
    let ok = account.len() >= 3 && account.len() <= 10 && account.bytes().all(|b| b.is_ascii_digit());
    (ok && account.starts_with('2') && !account.starts_with("28") && !account.starts_with("29"))
        .then(|| account[..3].to_owned())
}

/// Depreciation rubric of an asset account: 21x → 281x, 22x → 282x,
/// 23x → 283x; none for land (231), financial assets and the rest.
pub fn depreciation_account(account: &str) -> Option<String> {
    let r = rubric(account)?;
    // Land (231) and assets in progress (239) are not depreciated.
    let depreciable = matches!(&r[..2], "21" | "22" | "23") && r != "231" && r != "239";
    depreciable.then(|| format!("28{}", &r[1..]))
}

/// Account of the depreciation expense: 6191, 6192 or 6193.
pub fn dotation_account(account: &str) -> Option<&'static str> {
    match rubric(account)?.get(..2)? {
        "21" => Some("6191"),
        "22" => Some("6192"),
        "23" => Some("6193"),
        _ => None,
    }
}

/// Moroccan declining coefficient (hundredths) of a life in years.
pub fn coefficient(years: i32) -> Option<i64> {
    match years {
        3 | 4 => Some(150),
        5 | 6 => Some(200),
        7..=100 => Some(300),
        _ => None,
    }
}

// ---------------------------------------------------------------- dates

/// Days since 1970-01-01 of a civil date (proleptic Gregorian).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Civil date of a day number.
pub fn civil(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (
        i32::try_from(y).unwrap_or(0),
        u32::try_from(m).unwrap_or(1),
        u32::try_from(d).unwrap_or(1),
    )
}

fn month_len(y: i32, m: u32) -> u32 {
    match m {
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => 31,
    }
}

/// Day number of `AAAA-MM-JJ`; `None` if not a real date (1900–2200).
pub fn day(text: &str) -> Option<i64> {
    let t = text.trim();
    if t.len() != 10 || t.as_bytes().get(4) != Some(&b'-') || t.as_bytes().get(7) != Some(&b'-') {
        return None;
    }
    let y: i32 = t.get(..4)?.parse().ok()?;
    let m: u32 = t.get(5..7)?.parse().ok()?;
    let d: u32 = t.get(8..10)?.parse().ok()?;
    let ok = (1900..=2200).contains(&y) && (1..=12).contains(&m) && d >= 1 && d <= month_len(y, m);
    ok.then(|| days_from_civil(i64::from(y), i64::from(m), i64::from(d)))
}

/// `AAAA-MM-JJ` of a day number.
pub fn date(days: i64) -> String {
    let (y, m, d) = civil(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Last day of the month `AAAA-MM`.
pub fn month_end(period: &str) -> Option<i64> {
    let (y, m) = period.split_once('-')?;
    let (y, m): (i32, u32) = (y.parse().ok()?, m.parse().ok()?);
    if !(1..=12).contains(&m) {
        return None;
    }
    Some(days_from_civil(
        i64::from(y),
        i64::from(m),
        i64::from(month_len(y, m)),
    ))
}

/// Same day `months` later (clamped to the end of the month).
fn add_months(days: i64, months: i32) -> i64 {
    let (y, m, d) = civil(days);
    let total = i64::from(y) * 12 + i64::from(m) - 1 + i64::from(months);
    let (ny, nm) = (total.div_euclid(12), total.rem_euclid(12) + 1);
    let ny32 = i32::try_from(ny).unwrap_or(0);
    let nm32 = u32::try_from(nm).unwrap_or(1);
    days_from_civil(ny, nm, i64::from(d.min(month_len(ny32, nm32))))
}

/// Fiscal year (year of its last month) of a month, for a fiscal year
/// opening in `start_month`.
pub fn fiscal_year(y: i32, m: u32, start_month: u32) -> i32 {
    if (2..=12).contains(&start_month) && m >= start_month {
        y + 1
    } else {
        y
    }
}

/// First and last day of a fiscal year.
pub fn fiscal_bounds(fy: i32, start_month: u32) -> (i64, i64) {
    if !(2..=12).contains(&start_month) {
        let y = i64::from(fy);
        return (days_from_civil(y, 1, 1), days_from_civil(y, 12, 31));
    }
    let first = days_from_civil(i64::from(fy - 1), i64::from(start_month), 1);
    let last = days_from_civil(i64::from(fy), i64::from(start_month), 1) - 1;
    (first, last)
}

fn round(v: Decimal) -> i64 {
    v.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_i64()
        .unwrap_or(0)
}

// ---------------------------------------------------------- the engine

/// Cumulated depreciation of a linear asset at the end of day `at`.
fn linear_at(a: &Asset, at: i64) -> i64 {
    let start = a.start();
    let total = add_months(start, a.life_months) - start;
    let until = a.disposal().map_or(at, |d| d.min(at));
    let elapsed = (until - start + 1).clamp(0, total.max(1));
    if total <= 0 {
        return 0;
    }
    round(Decimal::from(a.cost) * Decimal::from(elapsed) / Decimal::from(total))
}

/// One fiscal year of a declining plan: its year, months of depreciation
/// and annuity.
#[derive(Debug, Clone, Copy)]
struct Annuity {
    fy: i32,
    months: u32,
    /// Months of the year after which the annuity is complete.
    first_month: u32,
    amount: i64,
}

/// Annuities of a declining asset, fiscal year by fiscal year.
fn declining_annuities(a: &Asset, start_month: u32) -> Vec<Annuity> {
    let years = a.life_months / 12;
    let Some(coef) = coefficient(years) else {
        return Vec::new();
    };
    let rate = Decimal::new(coef, 2) / Decimal::from(years);
    let (y, m, _) = civil(a.start());
    let fy1 = fiscal_year(y, m, start_month);
    let (_, fy1_end) = fiscal_bounds(fy1, start_month);
    let (ey, em, _) = civil(fy1_end);
    let first_months = (ey - y) as u32 * 12 + em + 1 - m;
    let disposal = a.disposal().map(|d| {
        let (dy, dm, _) = civil(d);
        (fiscal_year(dy, dm, start_month), dy, dm)
    });
    let mut out = Vec::new();
    let mut nbv = a.cost;
    for k in 1..=years {
        let fy = fy1 + k - 1;
        let full = if k == 1 { first_months } else { 12 };
        let declining = if k == 1 {
            round(Decimal::from(a.cost) * rate * Decimal::from(full) / Decimal::from(12))
        } else {
            round(Decimal::from(nbv) * rate)
        };
        let remaining = years - k + 1;
        let linear = if k == 1 {
            0
        } else {
            round(Decimal::from(nbv) / Decimal::from(remaining))
        };
        let mut amount = if remaining <= 1 {
            nbv
        } else {
            declining.max(linear).min(nbv)
        };
        let mut months = full;
        let first_month = 12 - full;
        if let Some((dfy, dy, dm)) = disposal {
            if fy > dfy {
                break;
            }
            if fy == dfy {
                let (sy, sm, _) = civil(fiscal_bounds(fy, start_month).0);
                let index = (dy - sy) as u32 * 12 + dm + 1 - sm;
                let held = index.saturating_sub(first_month).min(full);
                amount = round(Decimal::from(amount) * Decimal::from(held) / Decimal::from(full.max(1)));
                months = held;
            }
        }
        nbv -= amount;
        out.push(Annuity {
            fy,
            months,
            first_month,
            amount,
        });
        if nbv <= 0 || disposal.is_some_and(|(dfy, ..)| fy == dfy) {
            break;
        }
    }
    out
}

/// Cumulated depreciation at the end of day `at`.
pub fn depreciation_at(a: &Asset, start_month: u32, at: i64) -> i64 {
    match a.method {
        Method::None => 0,
        Method::Linear => linear_at(a, at),
        Method::Declining => {
            let (y, m, d) = civil(at);
            // A month counts once it is over.
            let done = if d == month_len(y, m) {
                (y, m)
            } else if m == 1 {
                (y - 1, 12)
            } else {
                (y, m - 1)
            };
            let fy_at = fiscal_year(done.0, done.1, start_month);
            let (sy, sm, _) = civil(fiscal_bounds(fy_at, start_month).0);
            let index = (done.0 - sy) * 12 + done.1 as i32 + 1 - sm as i32;
            let mut cum = 0;
            for an in declining_annuities(a, start_month) {
                if an.fy < fy_at {
                    cum += an.amount;
                } else if an.fy == fy_at {
                    let elapsed = (index - an.first_month as i32).clamp(0, an.months as i32);
                    cum += round(
                        Decimal::from(an.amount) * Decimal::from(elapsed) / Decimal::from(an.months.max(1)),
                    );
                }
            }
            cum
        }
    }
}

/// Depreciation charged between two days (inclusive).
pub fn dotation_between(a: &Asset, start_month: u32, from: i64, to: i64) -> i64 {
    depreciation_at(a, start_month, to) - depreciation_at(a, start_month, from - 1)
}

/// Net book value and gain (+) or loss (−) of a disposal.
pub fn disposal_result(a: &Asset, start_month: u32) -> Option<(i64, i64)> {
    let d = a.disposal()?;
    let nbv = a.cost - depreciation_at(a, start_month, d);
    Some((nbv, a.disposal_price.unwrap_or(0) - nbv))
}

/// One fiscal year of a depreciation plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlanYear {
    pub fiscal_year: i32,
    pub start: String,
    pub end: String,
    /// Net book value at the opening (cents).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub opening: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub dotation: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cumulated: i64,
    /// Net book value at the closing (cents).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub closing: i64,
}

/// Depreciation plan, fiscal year by fiscal year, until the asset is
/// fully depreciated or disposed of.
pub fn plan(a: &Asset, start_month: u32) -> Vec<PlanYear> {
    if a.method == Method::None {
        return Vec::new();
    }
    let (y, m, _) = civil(a.start());
    let first_fy = fiscal_year(y, m, start_month);
    let mut out = Vec::new();
    let mut cum = 0;
    for fy in first_fy..=first_fy + MAX_LIFE_MONTHS / 12 + 1 {
        let (first, last) = fiscal_bounds(fy, start_month);
        let next = depreciation_at(a, start_month, last);
        out.push(PlanYear {
            fiscal_year: fy,
            start: date(first),
            end: date(last),
            opening: a.cost - cum,
            dotation: next - cum,
            cumulated: next,
            closing: a.cost - next,
        });
        cum = next;
        if cum >= a.cost || a.disposed_by(last) {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests;
