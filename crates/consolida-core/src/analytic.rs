//! Analytical allocation (roadmap step 4): the amounts booked on the
//! « Non réparti » BU of an entity are allocated to its BUs by rules.
//!
//! Decisions of the owner (08/12/2026):
//! - budget and actuals alike, products and charges alike;
//! - when several rules match an amount, the most precise one applies: a
//!   sub-account of the entity (its own account code, longest prefix first)
//!   beats a group account (the account itself before its parents), which
//!   beats a rule on the nature (`PRODUIT` or `CHARGE`, then all);
//! - the result is written as a recomputable batch; what no rule allocates
//!   (fixed charges that cannot be assigned) stays visible on the
//!   « Non réparti » BU.
//!
//! Pure computations only. Every amount is split with the largest remainder
//! method: the parts (kept share included) sum exactly to the source amount
//! (CLAUDE.md C5, §6 invariant 4).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::money::{allocate_largest_remainder, Money};

/// Basis points in 100 %.
pub const FULL_BPS: i32 = 10_000;

/// What a rule matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum RuleScope {
    /// Own account code of the entity (code of the imported balance), by
    /// prefix: `61311` matches `61311000` and `613115`.
    SubAccount,
    /// Group account (poste), with its sub-accounts in the chart.
    Account,
    /// Every amount of a nature: `PRODUIT`, `CHARGE`, or `""` for all.
    Nature,
}

/// How a rule splits the amounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum RuleMethod {
    /// Fixed percentages by BU; the rest (up to 100 %) stays unallocated.
    Shares,
    /// An allocation key of the settings (fixed shares, driver or revenue).
    Key,
}

/// Share of a BU in a `SHARES` rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RuleShare {
    pub bu: String,
    /// Share in basis points (10 000 = 100 %).
    pub bps: i32,
}

/// An allocation rule of an entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AnalyticRule {
    pub code: String,
    pub label: String,
    pub scope: RuleScope,
    /// Sub-account prefix, group account code, or nature (see `RuleScope`).
    pub pattern: String,
    pub method: RuleMethod,
    #[serde(default)]
    pub shares: Vec<RuleShare>,
    /// Allocation key code, for the `KEY` method.
    #[serde(default)]
    pub key: Option<String>,
    pub active: bool,
}

/// An amount to allocate (one fact of the « Non réparti » BU).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceAmount {
    /// Own account code of the entity.
    pub source_code: String,
    /// The group account, then its parents up to the root.
    pub accounts: Vec<String>,
    /// `PRODUIT` or `CHARGE`.
    pub nature: String,
    pub cents: i64,
}

/// Weights of a rule: by target BU, plus the weight kept unallocated.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Weights {
    pub targets: Vec<(String, Decimal)>,
    pub kept: Decimal,
}

impl Weights {
    /// Weights of a `SHARES` rule: the basis points, the rest kept.
    pub fn of_shares(shares: &[RuleShare]) -> Self {
        let total: i32 = shares.iter().map(|s| s.bps.max(0)).sum();
        Weights {
            targets: shares
                .iter()
                .map(|s| (s.bu.clone(), Decimal::from(s.bps.max(0))))
                .collect(),
            kept: Decimal::from((FULL_BPS - total).max(0)),
        }
    }

    fn usable(&self) -> bool {
        self.targets.iter().any(|(_, w)| *w > Decimal::ZERO)
    }
}

/// Part of an amount given to a BU.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub bu: String,
    pub cents: i64,
}

/// Outcome for one source amount.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Allocation {
    /// Index of the rule applied, if any.
    pub rule: Option<usize>,
    /// Parts given to the BUs (zero parts left out).
    pub parts: Vec<Part>,
    /// Amount that stays on the « Non réparti » BU.
    pub kept: i64,
    /// The rule matched but its key has no usable weight.
    pub empty_key: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RuleError {
    #[error("missing code")]
    Code,
    #[error("duplicate code")]
    DuplicateCode,
    #[error("missing pattern")]
    Pattern,
    #[error("unknown nature")]
    Nature,
    #[error("same scope and pattern as another rule")]
    DuplicatePattern,
    #[error("no target")]
    NoTarget,
    #[error("share out of range")]
    Share,
    #[error("shares above 100 %")]
    Total,
    #[error("duplicate target")]
    DuplicateTarget,
    #[error("missing key")]
    Key,
}

impl RuleError {
    /// i18n key of the error (under `analytic.errors`).
    pub fn key(self) -> &'static str {
        match self {
            RuleError::Code => "analytic.errors.code",
            RuleError::DuplicateCode => "analytic.errors.duplicateCode",
            RuleError::Pattern => "analytic.errors.pattern",
            RuleError::Nature => "analytic.errors.nature",
            RuleError::DuplicatePattern => "analytic.errors.duplicatePattern",
            RuleError::NoTarget => "analytic.errors.noTarget",
            RuleError::Share => "analytic.errors.share",
            RuleError::Total => "analytic.errors.total",
            RuleError::DuplicateTarget => "analytic.errors.duplicateTarget",
            RuleError::Key => "analytic.errors.key",
        }
    }
}

/// Checks a set of rules on its own (the BUs, accounts and keys they name
/// are checked by the caller). Returns the index of the faulty rule.
pub fn validate(rules: &[AnalyticRule]) -> Result<(), (usize, RuleError)> {
    for (i, r) in rules.iter().enumerate() {
        let fail = |e| Err((i, e));
        if r.code.trim().is_empty() {
            return fail(RuleError::Code);
        }
        if rules[..i].iter().any(|o| o.code == r.code) {
            return fail(RuleError::DuplicateCode);
        }
        match r.scope {
            RuleScope::Nature => {
                if !["", "PRODUIT", "CHARGE"].contains(&r.pattern.as_str()) {
                    return fail(RuleError::Nature);
                }
            }
            _ => {
                if r.pattern.trim().is_empty() {
                    return fail(RuleError::Pattern);
                }
            }
        }
        if r.active
            && rules[..i]
                .iter()
                .any(|o| o.active && o.scope == r.scope && o.pattern == r.pattern)
        {
            return fail(RuleError::DuplicatePattern);
        }
        match r.method {
            RuleMethod::Shares => {
                if r.shares.is_empty() {
                    return fail(RuleError::NoTarget);
                }
                if r.shares.iter().any(|s| s.bps <= 0 || s.bps > FULL_BPS) {
                    return fail(RuleError::Share);
                }
                if r.shares.iter().map(|s| i64::from(s.bps)).sum::<i64>() > i64::from(FULL_BPS) {
                    return fail(RuleError::Total);
                }
                for (j, s) in r.shares.iter().enumerate() {
                    if r.shares[..j].iter().any(|o| o.bu == s.bu) {
                        return fail(RuleError::DuplicateTarget);
                    }
                }
            }
            RuleMethod::Key => {
                if r.key.as_deref().is_none_or(|k| k.trim().is_empty()) {
                    return fail(RuleError::Key);
                }
            }
        }
    }
    Ok(())
}

/// Precision of a rule for an amount (higher = more precise), or `None`
/// when it does not match.
fn precision(rule: &AnalyticRule, amount: &SourceAmount) -> Option<(u8, usize)> {
    if !rule.active {
        return None;
    }
    match rule.scope {
        RuleScope::SubAccount => {
            let p = rule.pattern.trim();
            (!p.is_empty() && amount.source_code.starts_with(p)).then_some((3, p.len()))
        }
        RuleScope::Account => amount
            .accounts
            .iter()
            .position(|a| *a == rule.pattern)
            .map(|depth| (2, usize::MAX - depth)),
        RuleScope::Nature => match rule.pattern.as_str() {
            "" => Some((1, 0)),
            n if n == amount.nature => Some((1, 1)),
            _ => None,
        },
    }
}

/// The rule that applies to an amount: the most precise; on a tie (which
/// `validate` prevents), the first one.
pub fn select(rules: &[AnalyticRule], amount: &SourceAmount) -> Option<usize> {
    let mut best: Option<(usize, (u8, usize))> = None;
    for (i, r) in rules.iter().enumerate() {
        if let Some(p) = precision(r, amount) {
            if best.is_none_or(|(_, b)| p > b) {
                best = Some((i, p));
            }
        }
    }
    best.map(|(i, _)| i)
}

/// Splits one amount with weights. Without usable weights everything is
/// kept.
pub fn split(cents: i64, weights: &Weights) -> (Vec<Part>, i64) {
    if cents == 0 || !weights.usable() {
        return (Vec::new(), cents);
    }
    let mut all: Vec<Decimal> = weights
        .targets
        .iter()
        .map(|(_, w)| (*w).max(Decimal::ZERO))
        .collect();
    all.push(weights.kept.max(Decimal::ZERO));
    let Ok(parts) = allocate_largest_remainder(Money::from_cents(cents), &all) else {
        return (Vec::new(), cents);
    };
    let kept = parts.last().map_or(0, |m| m.cents());
    let given = weights
        .targets
        .iter()
        .zip(parts.iter())
        .filter(|(_, m)| m.cents() != 0)
        .map(|((bu, _), m)| Part {
            bu: bu.clone(),
            cents: m.cents(),
        })
        .collect();
    (given, kept)
}

/// Allocates every amount. `weights[i]` gives the weights of `rules[i]`
/// (`None`: a key with no usable weight).
pub fn allocate(
    amounts: &[SourceAmount],
    rules: &[AnalyticRule],
    weights: &[Option<Weights>],
) -> Vec<Allocation> {
    amounts
        .iter()
        .map(|a| {
            let Some(rule) = select(rules, a) else {
                return Allocation {
                    kept: a.cents,
                    ..Allocation::default()
                };
            };
            match weights.get(rule).and_then(Option::as_ref).filter(|w| w.usable()) {
                Some(w) => {
                    let (parts, kept) = split(a.cents, w);
                    Allocation {
                        rule: Some(rule),
                        parts,
                        kept,
                        empty_key: false,
                    }
                }
                None => Allocation {
                    rule: Some(rule),
                    parts: Vec::new(),
                    kept: a.cents,
                    empty_key: true,
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn rule(code: &str, scope: RuleScope, pattern: &str, shares: &[(&str, i32)]) -> AnalyticRule {
        AnalyticRule {
            code: code.into(),
            label: String::new(),
            scope,
            pattern: pattern.into(),
            method: RuleMethod::Shares,
            shares: shares
                .iter()
                .map(|(bu, bps)| RuleShare {
                    bu: (*bu).into(),
                    bps: *bps,
                })
                .collect(),
            key: None,
            active: true,
        }
    }

    fn amount(source: &str, accounts: &[&str], nature: &str, cents: i64) -> SourceAmount {
        SourceAmount {
            source_code: source.into(),
            accounts: accounts.iter().map(|a| (*a).to_string()).collect(),
            nature: nature.into(),
            cents,
        }
    }

    #[test]
    fn the_most_precise_rule_applies() {
        let rules = vec![
            rule("ALL", RuleScope::Nature, "", &[("A", 10_000)]),
            rule("CH", RuleScope::Nature, "CHARGE", &[("A", 10_000)]),
            rule("P613", RuleScope::Account, "613", &[("A", 10_000)]),
            rule("P6131", RuleScope::Account, "6131", &[("A", 10_000)]),
            rule("S61", RuleScope::SubAccount, "61", &[("A", 10_000)]),
            rule("S6131", RuleScope::SubAccount, "61311", &[("A", 10_000)]),
        ];
        let a = amount("61311000", &["6131", "613", "61"], "CHARGE", 100);
        assert_eq!(select(&rules, &a), Some(5));
        let a = amount("61320000", &["6131", "613", "61"], "CHARGE", 100);
        assert_eq!(select(&rules, &a), Some(4));
        let a = amount("71100000", &["7111", "711"], "PRODUIT", 100);
        assert_eq!(select(&rules, &a), Some(0));
        let rules2 = &rules[..4];
        let a = amount("61311000", &["6131", "613", "61"], "CHARGE", 100);
        assert_eq!(select(rules2, &a), Some(3));
        let a = amount("61400000", &["614", "61"], "CHARGE", 100);
        assert_eq!(select(rules2, &a), Some(1));
        let mut inactive = rules.clone();
        for r in &mut inactive {
            r.active = false;
        }
        assert_eq!(select(&inactive, &a), None);
    }

    #[test]
    fn shares_below_100_keep_the_rest() {
        let w = Weights::of_shares(&[
            RuleShare {
                bu: "A".into(),
                bps: 6_000,
            },
            RuleShare {
                bu: "B".into(),
                bps: 2_500,
            },
        ]);
        let (parts, kept) = split(100_001, &w);
        assert_eq!(
            parts,
            vec![
                Part {
                    bu: "A".into(),
                    cents: 60_001
                },
                Part {
                    bu: "B".into(),
                    cents: 25_000
                }
            ]
        );
        assert_eq!(kept, 15_000);
        let (parts, kept) = split(-1_000, &w);
        assert_eq!(parts.iter().map(|p| p.cents).sum::<i64>() + kept, -1_000);
    }

    #[test]
    fn unmatched_and_empty_keys_stay_unallocated() {
        let mut keyed = rule("K", RuleScope::Account, "613", &[]);
        keyed.method = RuleMethod::Key;
        keyed.key = Some("SC".into());
        let rules = vec![keyed];
        let out = allocate(
            &[
                amount("6131", &["6131", "613"], "CHARGE", 500),
                amount("6141", &["6141", "614"], "CHARGE", 700),
            ],
            &rules,
            &[None],
        );
        assert_eq!((out[0].rule, out[0].kept, out[0].empty_key), (Some(0), 500, true));
        assert_eq!((out[1].rule, out[1].kept, out[1].empty_key), (None, 700, false));
    }

    #[test]
    fn validation_catches_bad_rules() {
        let ok = rule("A", RuleScope::Account, "613", &[("X", 5_000), ("Y", 5_000)]);
        assert_eq!(validate(std::slice::from_ref(&ok)), Ok(()));
        let cases: Vec<(Vec<AnalyticRule>, RuleError)> = vec![
            (
                vec![rule(" ", RuleScope::Account, "613", &[("X", 1)])],
                RuleError::Code,
            ),
            (vec![ok.clone(), ok.clone()], RuleError::DuplicateCode),
            (
                vec![rule("B", RuleScope::SubAccount, "", &[("X", 1)])],
                RuleError::Pattern,
            ),
            (
                vec![rule("B", RuleScope::Nature, "AUTRE", &[("X", 1)])],
                RuleError::Nature,
            ),
            (
                vec![ok.clone(), rule("B", RuleScope::Account, "613", &[("X", 1)])],
                RuleError::DuplicatePattern,
            ),
            (
                vec![rule("B", RuleScope::Account, "613", &[])],
                RuleError::NoTarget,
            ),
            (
                vec![rule("B", RuleScope::Account, "613", &[("X", 0)])],
                RuleError::Share,
            ),
            (
                vec![rule(
                    "B",
                    RuleScope::Account,
                    "613",
                    &[("X", 6_000), ("Y", 5_000)],
                )],
                RuleError::Total,
            ),
            (
                vec![rule(
                    "B",
                    RuleScope::Account,
                    "613",
                    &[("X", 1_000), ("X", 1_000)],
                )],
                RuleError::DuplicateTarget,
            ),
        ];
        for (rules, expected) in cases {
            assert_eq!(validate(&rules).map_err(|e| e.1), Err(expected), "{rules:?}");
        }
        let mut keyed = rule("K", RuleScope::Account, "613", &[]);
        keyed.method = RuleMethod::Key;
        assert_eq!(validate(&[keyed]).map_err(|e| e.1), Err(RuleError::Key));
        let mut off = rule("B", RuleScope::Account, "613", &[("X", 1)]);
        off.active = false;
        assert_eq!(validate(&[ok, off]), Ok(()));
    }

    proptest! {
        /// §6 invariant 4: no cent created or destroyed.
        #[test]
        fn allocation_preserves_every_cent(
            cents in -1_000_000_000_000i64..1_000_000_000_000,
            shares in proptest::collection::vec(1i32..4_000, 1..4),
        ) {
            let shares: Vec<RuleShare> = shares
                .into_iter()
                .enumerate()
                .map(|(i, bps)| RuleShare { bu: format!("B{i}"), bps })
                .collect();
            prop_assume!(shares.iter().map(|s| s.bps).sum::<i32>() <= FULL_BPS);
            let (parts, kept) = split(cents, &Weights::of_shares(&shares));
            prop_assert_eq!(parts.iter().map(|p| p.cents).sum::<i64>() + kept, cents);
            for p in &parts {
                prop_assert_eq!(p.cents.signum(), cents.signum());
            }
        }
    }
}
