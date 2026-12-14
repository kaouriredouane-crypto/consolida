//! Import of source files (PRD §4, ARCHITECTURE §4). The interface reads
//! the workbook (SheetJS) and sends the cells of one sheet as text; this
//! module, pure, detects the layout, normalises the rows into facts,
//! applies the account mapping and runs the controls. The service then
//! writes an import batch.

mod analyze;
pub mod number;
pub mod period;
mod prepare;
pub mod profile;
mod propose;
pub mod table;
mod table_ifrs;
mod table_invest;
mod table_links;
mod table_receivables;
pub mod text;

use serde::{Deserialize, Serialize};

pub use analyze::analyze;
pub use period::Label;
pub use prepare::{prepare, ImportContext, Prepared, Record};

/// Largest sheet accepted (rows) and largest cell (bytes), ARCHITECTURE §4.
pub const MAX_ROWS: usize = 2_000_000;
pub const MAX_CELL_BYTES: usize = 32 * 1024;
/// Value of `ImportConfig::bu` for figures with no business unit yet (an
/// entity's trial balance before any analytical split): each row goes to
/// the « Non réparti » BU of its entity, created when the batch is written.
pub const UNALLOCATED: &str = "*";

/// Code of the « Non réparti » BU of an entity (20 characters at most).
pub fn unallocated_bu(entity: &str) -> String {
    let head: String = entity.chars().take(17).collect();
    format!("{head}-NR")
}

/// Issues listed one by one (the others are counted).
pub const MAX_LISTED_ISSUES: usize = 300;

/// What a column of the sheet holds (PRD §4.3 step 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "ImportField"))]
pub enum Field {
    AccountCode,
    AccountLabel,
    /// Amount of the row's account; its period is the column's or the row's.
    Amount,
    /// Amount of the account named by the column header (months in rows).
    AccountColumn,
    /// Debit of a trial balance: the row's amount is debit − credit for a
    /// charge account and credit − debit for a product account.
    Debit,
    /// Credit of a trial balance (see `Debit`).
    Credit,
    Period,
    Entity,
    Bu,
    /// Partner entity of an intragroup flow.
    Partner,
    Version,
    Ignore,
}

/// Layout of the amounts (PRD §4.3 step 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Orientation {
    MonthsInColumns,
    MonthsInRows,
    PeriodColumn,
}

/// One column: its header, what it holds and, for an amount column, the
/// period read in its header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ColumnSpec {
    /// 0-based column index.
    pub index: u32,
    pub header: String,
    pub field: Field,
    pub period: Option<Label>,
}

/// Layout detected in a sheet (steps 2 to 4), adjustable by the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SheetAnalysis {
    /// Rows are numbered from 1, as in the spreadsheet.
    pub header_row: u32,
    pub first_row: u32,
    pub last_row: u32,
    pub orientation: Orientation,
    pub columns: Vec<ColumnSpec>,
    /// Number of rows in the sheet.
    pub rows: u32,
}

/// What a sheet holds: amounts (budget, actuals, landing) or activity
/// driver quantities (students, beds, hours…), in hundredths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ImportTarget {
    #[default]
    Amounts,
    Drivers,
}

/// Everything the user chose in steps 2 to 5.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ImportConfig {
    #[serde(default)]
    pub target: ImportTarget,
    pub header_row: u32,
    pub first_row: u32,
    pub last_row: u32,
    pub columns: Vec<ColumnSpec>,
    /// First month of the fiscal year (`AAAA-MM`): months named without a
    /// year, quarters and half-years are placed in it.
    pub start_period: String,
    /// Fixed for the whole file, or `None` to read it in a column.
    pub entity: Option<String>,
    pub bu: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Severity {
    /// Blocks the validation.
    Error,
    Warning,
}

/// A finding of the controls (step 7), located in the sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Issue {
    pub severity: Severity,
    /// i18n key (`import.issues.*`).
    pub key: String,
    pub row: Option<u32>,
    /// 0-based column index.
    pub column: Option<u32>,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IssueCount {
    pub severity: Severity,
    pub key: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "AccountSuggestion"))]
pub struct Suggestion {
    pub account: String,
    pub label_fr: String,
    pub label_en: String,
    /// 0 to 100.
    pub score: u32,
}

/// A source account without a group account (step 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct UnmappedLine {
    pub entity: String,
    pub code: String,
    pub label: String,
    pub rows: u32,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
    pub suggestions: Vec<Suggestion>,
    /// Group account that can be created for the line from its CGNC
    /// number (classes 6 and 7), when the group chart lacks it.
    pub proposal: Option<crate::project::settings::Account>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PivotRow {
    /// Group account, empty for the lines « à classer ».
    pub account: String,
    pub label_fr: String,
    pub label_en: String,
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub values: Vec<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
}

/// Account × month cross table of what will be imported (step 8).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Pivot {
    pub periods: Vec<String>,
    pub rows: Vec<PivotRow>,
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub totals: Vec<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
}

/// Result of steps 6 to 8.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ImportCheck {
    /// Facts that would be written.
    pub records: u32,
    /// Balance-sheet balances that would be written (classes 1 to 5 of a
    /// trial balance).
    #[serde(default)]
    pub positions: u32,
    pub rows_read: u32,
    /// Empty rows and total rows, left aside.
    pub rows_ignored: u32,
    pub entities: Vec<String>,
    pub bus: Vec<String>,
    pub versions: Vec<String>,
    pub periods: Vec<String>,
    pub unmapped: Vec<UnmappedLine>,
    pub counts: Vec<IssueCount>,
    pub issues: Vec<Issue>,
    pub preview: Pivot,
    /// Total read on the file's « Total » row, when it has one.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub file_total: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub imported_total: i64,
    /// An error prevents the validation.
    pub blocking: bool,
}
