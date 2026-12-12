//! Consolidation journal: elimination of the shares, goodwill, minority
//! interests, consolidated reserves, equity method, dividends. Each group
//! of lines (subsidiary and step) sums to zero.

use std::collections::BTreeMap;

use rust_decimal::Decimal;

use super::perimeter::Perimeter;
use super::scale::part;
use super::{year_month, JournalLine, JournalStep, Link, Method};
use crate::balance::{BalanceRowKind, Entry};
use crate::statements::defs::NET_INCOME_PREFIX;

/// Account the eliminated shares are posted on.
pub const SHARES_CODE: &str = "2510";

pub struct Context<'a> {
    pub perimeter: &'a Perimeter,
    pub factors: &'a BTreeMap<String, Decimal>,
    /// Converted balances, before integration.
    pub raw: &'a [Entry],
    /// Integrated balances.
    pub integrated: &'a [Entry],
    pub dividends: &'a [(String, String, String, i64)],
    /// Result lines of the months before an acquisition of the year.
    pub pre_acquisition: &'a [Entry],
    /// Integrated translation difference by entity.
    pub translation: &'a BTreeMap<String, i64>,
    pub closing: &'a str,
    pub fiscal_start: &'a str,
}

fn is_equity(code: &str) -> bool {
    matches!(
        code.get(0..3),
        Some("111" | "112" | "113" | "114" | "115" | "116" | "117" | "118")
    )
}

fn is_result(code: &str) -> bool {
    code.starts_with(NET_INCOME_PREFIX) || !matches!(code.chars().next(), Some('1'..='5'))
}

/// Equity (111 to 118, by 4-digit code) and result of an entity, as
/// credits counted positive.
fn own_funds(entries: &[Entry], entity: &str) -> (BTreeMap<String, i64>, i64) {
    let mut equity: BTreeMap<String, i64> = BTreeMap::new();
    let mut result = 0;
    for e in entries.iter().filter(|e| e.entity == entity) {
        if is_equity(&e.code) {
            *equity.entry(e.code.chars().take(4).collect()).or_default() -= e.cents;
        } else if e.code.is_empty() || is_result(&e.code) {
            result -= e.cents;
        }
    }
    (equity, result)
}

struct Group<'a> {
    subsidiary: &'a str,
    holder: Option<&'a str>,
    step: JournalStep,
    lines: Vec<JournalLine>,
}

impl<'a> Group<'a> {
    fn new(subsidiary: &'a str, holder: Option<&'a str>, step: JournalStep) -> Self {
        Self {
            subsidiary,
            holder,
            step,
            lines: Vec::new(),
        }
    }
    fn add(&mut self, kind: BalanceRowKind, code: &str, cents: i64) {
        if cents != 0 {
            self.lines.push(JournalLine {
                subsidiary: self.subsidiary.to_owned(),
                holder: self.holder.map(str::to_owned),
                step: self.step,
                kind,
                code: code.to_owned(),
                cents,
            });
        }
    }
    /// Closes the group: the consolidated reserves take the balance.
    fn close(mut self, out: &mut Vec<JournalLine>) {
        let rest: i64 = self.lines.iter().map(|l| l.cents).sum();
        self.add(BalanceRowKind::ConsolidatedReserves, "", -rest);
        out.extend(self.lines);
    }
}

fn months(from: (i32, u32), to: (i32, u32)) -> i64 {
    i64::from(to.0 - from.0) * 12 + i64::from(to.1) - i64::from(from.1)
}

/// Goodwill of a link (group share) and its amortization.
fn goodwill(cx: &Context, g: &mut Group, l: &Link, interest_h: Decimal) {
    let held = Decimal::new(l.interest_bps.into(), 4);
    let gw = part(interest_h * (Decimal::from(l.cost_cents) - held * Decimal::from(l.equity_cents)));
    if gw == 0 {
        return;
    }
    let (kind, dep) = if gw > 0 {
        (BalanceRowKind::Goodwill, BalanceRowKind::GoodwillDepreciation)
    } else {
        (BalanceRowKind::NegativeGoodwill, BalanceRowKind::NegativeGoodwill)
    };
    g.add(kind, "", gw);
    let (Some(acq), Some(close), Some(start)) = (
        year_month(&l.acquired),
        year_month(cx.closing),
        year_month(cx.fiscal_start),
    ) else {
        return;
    };
    if l.goodwill_years == 0 {
        return;
    }
    let cap = i64::from(l.goodwill_years) * 12;
    let done = |n: i64| part(Decimal::from(gw) * Decimal::from(n.clamp(0, cap)) / Decimal::from(cap));
    let acc = done(months(acq, close) + 1);
    let before = done(months(acq, start));
    let mut a = Group::new(g.subsidiary, g.holder, JournalStep::Amortization);
    a.add(dep, "", -acc);
    a.add(BalanceRowKind::GoodwillAmortization, "", acc - before);
    g.lines.extend(a.lines);
}

/// IFRS goodwill (group share) of each subsidiary integrated by full or
/// proportional method: the goodwill of its links, less the amortization
/// booked before `transition` (AAAA-MM), when IFRS 3 stopped it (IAS 36).
pub fn ifrs_goodwill(p: &Perimeter, transition: &str) -> BTreeMap<String, i64> {
    let mut out: BTreeMap<String, i64> = BTreeMap::new();
    for l in &p.links {
        let integrated = matches!(
            p.row(&l.subsidiary).map(|r| r.method),
            Some(Method::Full | Method::Proportional)
        );
        if !integrated {
            continue;
        }
        let ih = p.interest_of(&l.holder);
        let held = Decimal::new(l.interest_bps.into(), 4);
        let gw = part(ih * (Decimal::from(l.cost_cents) - held * Decimal::from(l.equity_cents)));
        if gw <= 0 {
            continue;
        }
        let before = match (year_month(&l.acquired), year_month(transition)) {
            (Some(acq), Some(at)) if l.goodwill_years > 0 => {
                let cap = i64::from(l.goodwill_years) * 12;
                part(Decimal::from(gw) * Decimal::from(months(acq, at).clamp(0, cap)) / Decimal::from(cap))
            }
            _ => 0,
        };
        *out.entry(l.subsidiary.clone()).or_default() += gw - before;
    }
    out
}

/// Net assets of an entity (equity and result, a credit counted positive).
pub fn net_assets(entries: &[Entry], entity: &str) -> (i64, i64) {
    let (equity, result) = own_funds(entries, entity);
    (equity.values().sum::<i64>() + result, result)
}

/// Result of an entity earned before its acquisition of the year, by
/// account (4 digits; empty: unclassified), unscaled, debit − credit.
fn pre_acquisition(cx: &Context, s: &str) -> BTreeMap<String, i64> {
    let mut out: BTreeMap<String, i64> = BTreeMap::new();
    for e in cx.pre_acquisition.iter().filter(|e| e.entity == s) {
        *out.entry(e.code.chars().take(4).collect()).or_default() += e.cents;
    }
    out
}

/// Takes the result earned before the acquisition out of the
/// consolidated result: it belongs to the acquired net assets (reserves
/// and minority interests). Returns that result, integrated, as a credit
/// counted positive.
fn before_acquisition(cx: &Context, s: &str, factor: Decimal, m: Decimal, out: &mut Vec<JournalLine>) -> i64 {
    let mut g = Group::new(s, None, JournalStep::PreAcquisition);
    let mut result = 0;
    for (code, cents) in pre_acquisition(cx, s) {
        let c = part(factor * Decimal::from(cents));
        let kind = if code.is_empty() {
            BalanceRowKind::Unclassified
        } else {
            BalanceRowKind::Account
        };
        g.add(kind, &code, -c);
        result -= c;
    }
    g.add(BalanceRowKind::Minority, "", -part(m * Decimal::from(result)));
    g.close(out);
    result
}

/// Integrated subsidiary (full or proportional).
fn integrated(cx: &Context, s: &str, factor: Decimal, out: &mut Vec<JournalLine>) {
    let p = cx.perimeter;
    let (equity, result) = own_funds(cx.integrated, s);
    let e: i64 = equity.values().sum();
    // Minority rate on the integrated amounts: 1 − interest / factor.
    let m = if factor.is_zero() {
        Decimal::ZERO
    } else {
        Decimal::ONE - p.interest_of(s) / factor
    };
    let mut g = Group::new(s, None, JournalStep::Shares);
    for (code, cents) in &equity {
        g.add(BalanceRowKind::Account, code, *cents);
    }
    g.add(BalanceRowKind::Minority, "", -part(m * Decimal::from(e)));
    for l in p.links.iter().filter(|l| l.subsidiary == s) {
        let fh = cx.factors.get(&l.holder).copied().unwrap_or_default();
        if fh.is_zero() {
            continue;
        }
        let ih = p.interest_of(&l.holder);
        let cost = Decimal::from(l.cost_cents);
        let mut h = Group::new(s, Some(&l.holder), JournalStep::Shares);
        h.add(BalanceRowKind::Account, SHARES_CODE, -part(fh * cost));
        // The minorities of the holder financed their share of the cost.
        h.add(BalanceRowKind::Minority, "", part((fh - ih) * cost));
        goodwill(cx, &mut h, l, ih);
        g.lines.extend(h.lines);
    }
    g.close(out);
    let before = before_acquisition(cx, s, factor, m, out);
    let minority = part(m * Decimal::from(result - before));
    let mut r = Group::new(s, None, JournalStep::MinorityResult);
    r.add(BalanceRowKind::MinorityResult, "", minority);
    r.add(BalanceRowKind::Minority, "", -minority);
    out.extend(r.lines);
    // The minorities bear their share of the translation difference.
    let t = cx.translation.get(s).copied().unwrap_or_default();
    let share = part(m * Decimal::from(t));
    let mut x = Group::new(s, None, JournalStep::Translation);
    x.add(BalanceRowKind::Translation, "", -share);
    x.add(BalanceRowKind::Minority, "", share);
    out.extend(x.lines);
}

/// Entity accounted for by the equity method.
fn equity_method(cx: &Context, s: &str, out: &mut Vec<JournalLine>) {
    let p = cx.perimeter;
    let (equity, result) = own_funds(cx.raw, s);
    let e: i64 = equity.values().sum();
    // Only the result earned since the acquisition is a share of result.
    let earned = result + pre_acquisition(cx, s).values().sum::<i64>();
    for l in p.links.iter().filter(|l| l.subsidiary == s) {
        let fh = cx.factors.get(&l.holder).copied().unwrap_or_default();
        if fh.is_zero() {
            continue;
        }
        let ih = p.interest_of(&l.holder);
        let share = fh * Decimal::new(l.interest_bps.into(), 4);
        let held = Decimal::new(l.interest_bps.into(), 4);
        let mut g = Group::new(s, Some(&l.holder), JournalStep::EquityMethod);
        g.add(
            BalanceRowKind::Account,
            SHARES_CODE,
            -part(fh * Decimal::from(l.cost_cents)),
        );
        g.add(
            BalanceRowKind::EquityMethod,
            "",
            part(share * Decimal::from(e + result)),
        );
        g.add(
            BalanceRowKind::EquityMethodResult,
            "",
            -part(share * Decimal::from(earned)),
        );
        let net_cost = Decimal::from(l.cost_cents) - held * Decimal::from(l.equity_cents);
        g.add(BalanceRowKind::Minority, "", part((fh - ih) * net_cost));
        goodwill(cx, &mut g, l, ih);
        g.close(out);
    }
}

/// Intragroup dividends: the product goes back to the reserves.
fn dividends(cx: &Context, out: &mut Vec<JournalLine>) {
    for (receiver, payer, code, cents) in cx.dividends {
        let eliminated = matches!(
            cx.perimeter.row(payer).map(|r| r.method),
            Some(Method::Parent | Method::Full | Method::Proportional | Method::Equity)
        );
        if !eliminated {
            continue;
        }
        let mut g = Group::new(payer, Some(receiver), JournalStep::Dividends);
        g.add(
            BalanceRowKind::Account,
            &code.chars().take(4).collect::<String>(),
            -cents,
        );
        g.close(out);
    }
}

pub fn build(cx: &Context) -> Vec<JournalLine> {
    let mut out = Vec::new();
    for row in &cx.perimeter.rows {
        match row.method {
            Method::Full | Method::Proportional => {
                let f = cx.factors.get(&row.entity).copied().unwrap_or_default();
                integrated(cx, &row.entity, f, &mut out);
            }
            Method::Equity => equity_method(cx, &row.entity, &mut out),
            Method::Parent | Method::Excluded => {}
        }
    }
    dividends(cx, &mut out);
    out
}
