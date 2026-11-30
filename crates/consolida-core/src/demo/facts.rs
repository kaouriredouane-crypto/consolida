//! Generation of the demo facts and the minimal aggregation engine used by
//! the mock-up. The full consolidation engine arrives in phase 3; the rules
//! applied here already follow ARCHITECTURE §5.2 (eliminations on matched
//! amounts, reciprocity gap isolated on a dedicated line).

use rust_decimal::Decimal;

use super::data::{
    self, Family, Sector, BUDGET_LINES, BUS, EDUCATION_COST_PROFILE, EDUCATION_REVENUE_PROFILE, ENTITIES,
    FLAT_PROFILE, IC_CHARGE_ACCOUNT, IC_REVENUE_ACCOUNT,
};
use super::rng::SplitMix64;
use crate::money::{allocate_largest_remainder, Money};

pub const SEED: u64 = 0x00A7_1A5C_0DE5_2027;
/// Fiscal years: 0 = 2025-2026 (prior year), 1 = 2026-2027 (current year).
pub const PRIOR_FY: u8 = 0;
pub const CURRENT_FY: u8 = 1;
/// Last closed month of the current fiscal year (0 = September → 6 = March).
pub const LAST_ACTUAL_MONTH: u8 = 6;
/// Budget of the prior year relative to the current one, in basis points.
const PRIOR_BUDGET_BPS: i64 = -600;
/// Month (index in the fiscal year) where the clinic forgot to book the
/// management fees: the deliberate reciprocity gap of the demo.
const IC_GAP_MONTH: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    Budget,
    Actual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Aggregated,
    Consolidated,
}

/// What a fact records. Eliminations only exist in consolidated mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Account(usize),
    /// Reciprocity gap (ligne « Écart de réciprocité intragroupe »).
    IcDiff,
}

#[derive(Debug, Clone, Copy)]
pub struct Fact {
    pub version: Version,
    pub fy: u8,
    pub month: u8,
    pub entity: usize,
    pub bu: usize,
    pub line: Line,
    /// Signed by impact on result: income positive, charges negative.
    pub cents: i64,
    pub partner: Option<usize>,
    pub elimination: bool,
}

pub struct Cube {
    pub facts: Vec<Fact>,
}

/// Rounds `amount × bps / 10 000` half away from zero, on integers.
pub fn apply_bps(amount: i64, bps: i64) -> i64 {
    let product = i128::from(amount) * i128::from(bps);
    let delta = (product + if product >= 0 { 5_000 } else { -5_000 }) / 10_000;
    amount + i64::try_from(delta).unwrap_or(0)
}

/// `numerator / denominator` in basis points, rounded half away from zero.
pub fn ratio_bps(numerator: i64, denominator: i64) -> Option<i32> {
    if denominator == 0 {
        return None;
    }
    let n = i128::from(numerator) * 10_000;
    let d = i128::from(denominator);
    let half = d.abs() / 2;
    let rounded = if (n >= 0) == (d > 0) {
        (n.abs() + half) / d.abs()
    } else {
        -((n.abs() + half) / d.abs())
    };
    i32::try_from(rounded).ok()
}

pub fn entity_index(code: &str) -> usize {
    ENTITIES.iter().position(|e| e.code == code).unwrap_or(0)
}

pub fn bu_index(code: &str) -> usize {
    BUS.iter().position(|b| b.code == code).unwrap_or(0)
}

pub fn account_index(code: &str) -> usize {
    data::ACCOUNTS.iter().position(|a| a.code == code).unwrap_or(0)
}

pub fn family_of(line: Line) -> Option<Family> {
    match line {
        Line::Account(i) => data::ACCOUNTS.get(i).map(|a| a.family),
        Line::IcDiff => None,
    }
}

fn monthly_split(annual_cents: i64, profile: &[i64; 12]) -> Vec<i64> {
    let weights: Vec<Decimal> = profile.iter().map(|w| Decimal::from(*w)).collect();
    allocate_largest_remainder(Money::from_cents(annual_cents), &weights)
        .map(|parts| parts.iter().map(|m| m.cents()).collect())
        .unwrap_or_else(|_| vec![0; 12])
}

impl Cube {
    /// Builds the deterministic demo dataset (budget and actuals of two
    /// fiscal years), then the consolidation eliminations.
    pub fn generate() -> Self {
        let mut rng = SplitMix64::new(SEED);
        let mut facts = Vec::new();

        for line in BUDGET_LINES {
            let bu = bu_index(line.bu);
            let bu_def = &BUS[bu];
            let entity = entity_index(bu_def.entity);
            let account = account_index(line.account);
            let family = data::ACCOUNTS[account].family;
            let sign = if family.is_income() { 1 } else { -1 };
            let partner = line.partner.map(entity_index);
            let is_ic = partner.is_some();
            // Both sides of an intragroup flow share the same monthly
            // profile, otherwise the budget itself would not be reciprocal.
            let profile = match (ENTITIES[entity].sector, family.is_income(), is_ic) {
                (_, _, true) => &FLAT_PROFILE,
                (Sector::HigherEducation, true, _) => &EDUCATION_REVENUE_PROFILE,
                (Sector::HigherEducation, false, _) => &EDUCATION_COST_PROFILE,
                _ => &FLAT_PROFILE,
            };

            for fy in [PRIOR_FY, CURRENT_FY] {
                let annual = line.annual_mad * 100;
                let annual = if fy == PRIOR_FY {
                    apply_bps(annual, PRIOR_BUDGET_BPS)
                } else {
                    annual
                };
                let budget = monthly_split(annual, profile);
                for (month, amount) in budget.iter().enumerate() {
                    let month = month as u8;
                    let base = Fact {
                        version: Version::Budget,
                        fy,
                        month,
                        entity,
                        bu,
                        line: Line::Account(account),
                        cents: sign * amount,
                        partner,
                        elimination: false,
                    };
                    facts.push(base);

                    let has_actual = fy == PRIOR_FY || month <= LAST_ACTUAL_MONTH;
                    if !has_actual {
                        continue;
                    }
                    // Intragroup flows carry no noise so that budget and
                    // actuals are reciprocal, except the deliberate gap.
                    let deviation = if is_ic {
                        0
                    } else if fy == CURRENT_FY {
                        line.story_bps + rng.symmetric(250)
                    } else {
                        line.story_bps / 3 + rng.symmetric(300)
                    };
                    let mut actual = apply_bps(*amount, deviation);
                    let forgotten = fy == CURRENT_FY
                        && month == IC_GAP_MONTH
                        && line.account == IC_CHARGE_ACCOUNT
                        && bu_def.entity == "CC";
                    if forgotten {
                        actual = 0;
                    }
                    facts.push(Fact {
                        version: Version::Actual,
                        cents: sign * actual,
                        ..base
                    });
                }
            }
        }

        let eliminations = Self::eliminations(&facts);
        facts.extend(eliminations);
        Self { facts }
    }

    /// ARCHITECTURE §5.2 step 4: for each pair of entities, period and
    /// version, eliminate the declared revenue and charge; the difference
    /// goes to the reciprocity-gap line (never absorbed silently).
    fn eliminations(facts: &[Fact]) -> Vec<Fact> {
        let revenue_account = account_index(IC_REVENUE_ACCOUNT);
        let charge_account = account_index(IC_CHARGE_ACCOUNT);
        let mut out = Vec::new();
        for version in [Version::Budget, Version::Actual] {
            for fy in [PRIOR_FY, CURRENT_FY] {
                for month in 0..12u8 {
                    for seller in 0..ENTITIES.len() {
                        for buyer in 0..ENTITIES.len() {
                            if seller == buyer {
                                continue;
                            }
                            let pick = |entity: usize, partner: usize, account: usize| -> (i64, usize) {
                                let mut total = 0;
                                let mut bu = 0;
                                for f in facts.iter().filter(|f| {
                                    f.version == version
                                        && f.fy == fy
                                        && f.month == month
                                        && f.entity == entity
                                        && f.partner == Some(partner)
                                        && f.line == Line::Account(account)
                                }) {
                                    total += f.cents;
                                    bu = f.bu;
                                }
                                (total, bu)
                            };
                            let (revenue, seller_bu) = pick(seller, buyer, revenue_account);
                            let (charge, buyer_bu) = pick(buyer, seller, charge_account);
                            if revenue == 0 && charge == 0 {
                                continue;
                            }
                            let template = Fact {
                                version,
                                fy,
                                month,
                                entity: seller,
                                bu: seller_bu,
                                line: Line::Account(revenue_account),
                                cents: 0,
                                partner: Some(buyer),
                                elimination: true,
                            };
                            out.push(Fact {
                                cents: -revenue,
                                ..template
                            });
                            out.push(Fact {
                                entity: buyer,
                                bu: buyer_bu,
                                line: Line::Account(charge_account),
                                cents: -charge,
                                partner: Some(seller),
                                ..template
                            });
                            // revenue > 0, charge < 0: the gap is their sum.
                            if revenue + charge != 0 {
                                out.push(Fact {
                                    line: Line::IcDiff,
                                    cents: revenue + charge,
                                    ..template
                                });
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// Sum of the facts matching `filter`, for a version, a fiscal year and
    /// an inclusive range of months, in the given mode.
    pub fn sum(
        &self,
        mode: Mode,
        version: Version,
        fy: u8,
        months: std::ops::RangeInclusive<u8>,
        filter: impl Fn(&Fact) -> bool,
    ) -> i64 {
        self.facts
            .iter()
            .filter(|f| {
                f.version == version
                    && f.fy == fy
                    && months.contains(&f.month)
                    && (mode == Mode::Consolidated || !f.elimination)
                    && filter(f)
            })
            .map(|f| f.cents)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(_: &Fact) -> bool {
        true
    }

    #[test]
    fn rounding_helpers() {
        assert_eq!(apply_bps(10_000, 450), 10_450);
        assert_eq!(apply_bps(-10_000, 450), -10_450);
        assert_eq!(apply_bps(3, 5_000), 5); // 1.5 → 2, half away from zero
        assert_eq!(ratio_bps(1, 3), Some(3_333));
        assert_eq!(ratio_bps(-2, 3), Some(-6_667));
        assert_eq!(ratio_bps(5, 0), None);
    }

    #[test]
    fn generation_is_deterministic() {
        let a = Cube::generate();
        let b = Cube::generate();
        assert_eq!(a.facts.len(), b.facts.len());
        assert!(a.facts.iter().zip(&b.facts).all(|(x, y)| x.cents == y.cents));
    }

    #[test]
    fn monthly_budget_sums_to_annual_budget() {
        let cube = Cube::generate();
        let med = bu_index("MED");
        let tuition = account_index("7111");
        let annual = cube.sum(Mode::Aggregated, Version::Budget, CURRENT_FY, 0..=11, |f| {
            f.bu == med && f.line == Line::Account(tuition)
        });
        assert_eq!(annual, 98_000_000 * 100);
    }

    #[test]
    fn eliminations_do_not_change_the_result() {
        // Invariant 3: aggregated − eliminations = consolidated, and the
        // eliminations are balanced (result unchanged, gap isolated).
        let cube = Cube::generate();
        for version in [Version::Budget, Version::Actual] {
            let aggregated = cube.sum(Mode::Aggregated, version, CURRENT_FY, 0..=11, all);
            let consolidated = cube.sum(Mode::Consolidated, version, CURRENT_FY, 0..=11, all);
            assert_eq!(aggregated, consolidated);
        }
    }

    #[test]
    fn intragroup_accounts_vanish_and_the_gap_is_visible() {
        let cube = Cube::generate();
        let revenue = account_index(IC_REVENUE_ACCOUNT);
        let charge = account_index(IC_CHARGE_ACCOUNT);
        let ytd = 0..=LAST_ACTUAL_MONTH;
        let consolidated_ic = cube.sum(
            Mode::Consolidated,
            Version::Actual,
            CURRENT_FY,
            ytd.clone(),
            |f| f.line == Line::Account(revenue) || f.line == Line::Account(charge),
        );
        assert_eq!(consolidated_ic, 0);
        let gap = cube.sum(
            Mode::Consolidated,
            Version::Actual,
            CURRENT_FY,
            ytd.clone(),
            |f| f.line == Line::IcDiff,
        );
        assert!(gap > 0, "the clinic's missing booking must show as a gap");
        let budget_gap = cube.sum(Mode::Consolidated, Version::Budget, CURRENT_FY, ytd, |f| {
            f.line == Line::IcDiff
        });
        assert_eq!(budget_gap, 0);
    }

    #[test]
    fn intragroup_budget_is_reciprocal_every_month() {
        let cube = Cube::generate();
        for month in 0..12u8 {
            let gap = cube.sum(
                Mode::Consolidated,
                Version::Budget,
                CURRENT_FY,
                month..=month,
                |f| f.line == Line::IcDiff,
            );
            assert_eq!(gap, 0, "month {month}");
        }
    }
}
