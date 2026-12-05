//! KPI formula language (ARCHITECTURE §5.4, PRD EX-K01): a small, safe
//! expression language read by a recursive-descent parser, never `eval`.
//! A formula only reads figures the engine already computed:
//!
//! ```text
//! expr    := term (('+'|'-') term)*
//! term    := factor (('*'|'/') factor)*
//! factor  := NUMBER | '(' expr ')' | '-' factor | call
//! call    := FAM|ACC|GRP|RUB|DRV '(' STRING ')'
//!          | REF|PREV|YTD|AVG|ABS '(' expr ')'
//!          | SAFE_DIV '(' expr ',' expr ')' | DAYS '(' ')' | MONTHS '(' ')'
//! ```
//!
//! A division by zero, or a figure that is missing, gives `None` (shown
//! « n.d. »): an indicator is never made up.
mod eval;
mod lexer;
mod parser;

#[cfg(test)]
mod tests;

pub use eval::{days_in_month, evaluate, Figures, Frame, Slot};
pub use parser::{parse, Expr, Func, Op, Selector};

use serde::{Deserialize, Serialize};

/// Longest formula accepted, in characters.
pub const MAX_FORMULA_LEN: usize = 1_000;
/// Deepest nesting accepted (parentheses and calls).
pub const MAX_DEPTH: usize = 24;

/// Why a formula is refused: an i18n key of `kpiFormula.errors`, the
/// offending text and its position (in characters, from 0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct FormulaError {
    pub key: String,
    pub detail: String,
    pub position: u32,
}

impl FormulaError {
    pub(crate) fn new(key: &str, detail: impl Into<String>, position: usize) -> Self {
        FormulaError {
            key: format!("kpiFormula.errors.{key}"),
            detail: detail.into(),
            position: u32::try_from(position).unwrap_or(u32::MAX),
        }
    }
}

/// Balances and totals read by `RUB`.
pub const BALANCES: [&str; 9] = [
    "GROSS_MARGIN",
    "VALUE_ADDED",
    "EBITDA",
    "OPERATING_RESULT",
    "CURRENT_RESULT",
    "NET_RESULT",
    "INCOME",
    "CHARGES",
    "SUPPORT_CHARGES",
];

/// What a formula may name, to check it before it is saved or run.
#[derive(Debug, Clone, Default)]
pub struct Known<'a> {
    pub families: &'a [&'a str],
    /// Account codes of the chart (`ACC`: a code or a prefix of one).
    pub accounts: Vec<&'a str>,
    pub groups: Vec<&'a str>,
    /// `None`: drivers are not checked (library formulas: a driver that
    /// was never imported makes the indicator unavailable, not invalid).
    pub drivers: Option<Vec<&'a str>>,
}

/// Every name the formula reads, checked against `known`.
pub fn check(expr: &Expr, known: &Known) -> Result<(), FormulaError> {
    let mut result = Ok(());
    expr.visit(&mut |e| {
        let Expr::Read(sel, at) = e else { return };
        if result.is_err() {
            return;
        }
        let ok = match sel {
            Selector::Family(c) => known.families.contains(&c.as_str()),
            Selector::Account(c) => {
                let prefix = c.strip_suffix('*');
                known.accounts.iter().any(|a| match prefix {
                    Some(p) => a.starts_with(p),
                    None => a == c,
                })
            }
            Selector::Group(c) => known.groups.contains(&c.as_str()),
            Selector::Balance(c) => BALANCES.contains(&c.as_str()),
            Selector::Driver(c) => known.drivers.as_ref().is_none_or(|d| d.contains(&c.as_str())),
        };
        if !ok {
            result = Err(FormulaError::new(sel.unknown_key(), sel.code(), *at));
        }
    });
    result
}
