//! Statement of changes in equity (IAS 1 §106, v1.9.3), from the IFRS
//! statement of financial position at the opening (closing of the
//! comparative year) and at the closing.
//!
//! - Columns: capital and premium, reserves and results, translation
//!   reserve, equity of the group, non-controlling interests, total.
//! - Rows: opening, net result, other comprehensive income, total
//!   comprehensive income, translation differences, capital changes,
//!   dividends (when entered), other movements, closing.
//! - Dividends are not in a trial balance: without an entry, the change
//!   left once the comprehensive income is taken out is shown on one line
//!   "dividends and other movements"; with an entry, the dividends take
//!   their line and what is left stays on "other movements", never
//!   absorbed.

use crate::statements::StatementLevel;

use super::defs;
use super::{value, Statements};

/// Columns of the statement.
pub const COLUMNS: [&str; 6] = [
    "capital",
    "reserves",
    "translation",
    "group",
    "nonControlling",
    "total",
];

/// One row: i18n key under `ifrsStatements.equity.rows`, the amounts of
/// the six columns (credit shown positive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquityRow {
    pub key: &'static str,
    pub level: StatementLevel,
    /// Hidden when empty.
    pub optional: bool,
    pub values: [i64; 6],
}

/// Capital, reserves, translation, non-controlling interests.
fn parts(s: &Statements) -> [i64; 4] {
    let e = &s.equity_liabilities;
    [
        value(e, "shareCapital") + value(e, "sharePremium"),
        value(e, "reserves") + value(e, defs::NET_INCOME),
        value(e, defs::TRANSLATION),
        value(e, defs::MINORITY),
    ]
}

fn row(key: &'static str, level: StatementLevel, optional: bool, p: [i64; 4]) -> EquityRow {
    let group = p[0] + p[1] + p[2];
    EquityRow {
        key,
        level,
        optional,
        values: [p[0], p[1], p[2], group, p[3], group + p[3]],
    }
}

/// The statement: `dividends` are the dividends of the period when entered
/// (group share, non-controlling share).
pub fn changes_in_equity(
    open: &Statements,
    close: &Statements,
    dividends: Option<(i64, i64)>,
) -> Vec<EquityRow> {
    use StatementLevel::{Line, Subtotal, Total};
    let (o, c) = (parts(open), parts(close));
    let result_minority = value(&close.income, defs::MINORITY_RESULT);
    let result_group = value(&close.income, defs::GROUP_RESULT);
    let (rm, tr) = (close.oci.remeasurements, close.oci.translation);
    let (remeasured, translated) = (rm.0 - rm.1, tr.0 - tr.1);
    let oci_minority = close.oci.minority();
    let earlier = -open.oci.translation.1;
    let mut rows = vec![
        row("opening", Total, false, o),
        row("netResult", Line, false, [0, result_group, 0, result_minority]),
        row("oci", Line, true, [0, remeasured, translated, oci_minority]),
        row(
            "totalComprehensive",
            Subtotal,
            false,
            [
                0,
                result_group + remeasured,
                translated,
                result_minority + oci_minority,
            ],
        ),
        // The opening net assets are translated again at the closing rate:
        // the earlier differences end in the reserves (minorities too).
        row(
            "translation",
            Line,
            true,
            [0, o[2] + translated - c[2], c[2] - o[2] - translated, earlier],
        ),
        row("capitalChanges", Line, true, [c[0] - o[0], 0, 0, 0]),
    ];
    let reserves = c[1] - o[1] - result_group - remeasured - (o[2] + translated - c[2]);
    let minority = c[3] - o[3] - result_minority - oci_minority - earlier;
    match dividends {
        Some((group, nci)) => {
            rows.push(row("dividends", Line, false, [0, -group, 0, -nci]));
            rows.push(row(
                "otherMovements",
                Line,
                true,
                [0, reserves + group, 0, minority + nci],
            ));
        }
        None => rows.push(row("dividendsAndOther", Line, false, [0, reserves, 0, minority])),
    }
    rows.push(row("closing", Total, false, c));
    rows
}
