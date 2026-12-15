//! Steps 5 to 8 of the import wizard: rows → facts, account mapping,
//! controls and the account × month preview. Pure: the same function
//! serves the preview and, unchanged, the final validation.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::analyze::is_total;
use super::number::{parse_amount, AmountError};
use super::period::{self, months, parse_label, Label};
use super::text::{fold, similarity};
use super::{
    Field, ImportCheck, ImportConfig, ImportTarget, Issue, IssueCount, Pivot, PivotRow, Severity, Suggestion,
    UnmappedLine, MAX_LISTED_ISSUES,
};
use crate::money::{split_evenly, Money};
use crate::project::model::{BusinessUnit, Entity};
use crate::project::settings::mapping::{self, SourceLine};
use crate::project::settings::{Account, DriverUnit, ProjectSettings};

/// Reference data the rows are checked against.
pub struct ImportContext<'a> {
    pub settings: &'a ProjectSettings,
    pub entities: &'a [Entity],
    pub bus: &'a [BusinessUnit],
    /// `BLOCK` or `TO_CLASSIFY` (EX-P13).
    pub unmapped_policy: &'a str,
}

/// One fact to write, traced to its source row (EX-I14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub row: u32,
    pub entity: String,
    pub bu: String,
    pub version: String,
    pub source_code: String,
    pub source_label: String,
    /// `None`: « à classer ».
    pub account: Option<String>,
    pub partner: Option<String>,
    pub period: String,
    pub cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Prepared {
    pub check: ImportCheck,
    pub records: Vec<Record>,
    /// Balance-sheet balances of a trial balance (classes 1 to 5): debit −
    /// credit, at the last month of the period, never mapped to the chart.
    pub positions: Vec<Record>,
}

/// Entity, BU, version, source code and label, partner, period.
type DuplicateKey<'a> = (
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    Option<&'a str>,
    &'a str,
);

/// A mistake in the configuration itself (not in the rows).
pub type ConfigError = &'static str;

struct Issues {
    listed: Vec<Issue>,
    counts: BTreeMap<(String, bool), u32>,
}

impl Issues {
    fn push(&mut self, severity: Severity, key: &str, row: Option<u32>, column: Option<u32>, value: &str) {
        *self
            .counts
            .entry((key.to_owned(), severity == Severity::Error))
            .or_default() += 1;
        if self.listed.len() < MAX_LISTED_ISSUES {
            self.listed.push(Issue {
                severity,
                key: key.to_owned(),
                row,
                column,
                value: value.chars().take(120).collect(),
            });
        }
    }
}

/// Resolves a cell to a code by code or by name, case and accents ignored.
struct Lookup {
    by_key: HashMap<String, String>,
}

impl Lookup {
    fn new<'a>(items: impl Iterator<Item = (&'a str, &'a str)>) -> Self {
        let mut by_key = HashMap::new();
        for (code, name) in items {
            by_key.insert(fold(name), code.to_owned());
        }
        Lookup { by_key }
    }
    fn with_codes<'a>(mut self, codes: impl Iterator<Item = &'a str>) -> Self {
        for code in codes {
            self.by_key.insert(fold(code), code.to_owned());
        }
        self
    }
    fn get(&self, text: &str) -> Option<&String> {
        self.by_key.get(&fold(text))
    }
}

/// A column holding amounts (of the row's account or of the header's).
fn is_amount(field: Field) -> bool {
    matches!(
        field,
        Field::Amount | Field::AccountColumn | Field::Debit | Field::Credit
    )
}

/// Balance-sheet account of a trial balance (classes 1 to 5 of the plan
/// comptable): kept as a position (balance at a date), not a flow.
fn is_balance_sheet(code: &str) -> bool {
    matches!(code.trim().chars().next(), Some('1'..='5'))
}

/// Signed amount of a trial-balance column: debit − credit for a charge,
/// credit − debit for a product. An account not yet mapped takes the sense
/// of its class (7: product).
fn signed(field: Field, cents: i64, nature: Option<&str>, source_code: &str) -> i64 {
    let product = nature.map_or_else(|| source_code.trim().starts_with('7'), |n| n == "PRODUIT");
    match (field, product) {
        (Field::Debit, true) | (Field::Credit, false) => -cents,
        _ => cents,
    }
}

fn cell(grid: &[Vec<String>], row: usize, col: u32) -> &str {
    grid.get(row)
        .and_then(|r| r.get(col as usize))
        .map_or("", |s| s.trim())
}

/// « 6131 Loyers » → (« 6131 », « Loyers »); a header without a code is a label.
fn split_header(header: &str) -> (String, String) {
    let h = header.trim();
    match h.split_once(char::is_whitespace) {
        Some((code, rest)) if code.chars().any(|c| c.is_ascii_digit()) => (
            code.to_owned(),
            rest.trim_start_matches([' ', '-', '–', ':']).trim().to_owned(),
        ),
        None if h.chars().all(|c| c.is_ascii_alphanumeric()) && h.chars().any(|c| c.is_ascii_digit()) => {
            (h.to_owned(), String::new())
        }
        _ => (String::new(), h.to_owned()),
    }
}

fn validate_config(cfg: &ImportConfig, rows: usize) -> Result<(), ConfigError> {
    let n = u32::try_from(rows).unwrap_or(u32::MAX);
    if cfg.first_row == 0
        || cfg.first_row > cfg.last_row
        || cfg.last_row > n
        || cfg.header_row >= cfg.first_row
    {
        return Err("import.config.zone");
    }
    if period::split(&cfg.start_period).is_none() {
        return Err("import.config.period");
    }
    let has = |f: Field| cfg.columns.iter().any(|c| c.field == f);
    let balance = has(Field::Debit) || has(Field::Credit);
    if !has(Field::Amount) && !has(Field::AccountColumn) && !balance {
        return Err("import.config.noAmount");
    }
    if (has(Field::Amount) || balance) && !has(Field::AccountCode) && !has(Field::AccountLabel) {
        return Err("import.config.noAccount");
    }
    if balance && cfg.target == ImportTarget::Drivers {
        return Err("import.config.balanceDrivers");
    }
    let needs_row_period = cfg
        .columns
        .iter()
        .any(|c| is_amount(c.field) && c.period.is_none());
    if needs_row_period && !has(Field::Period) {
        return Err("import.config.noPeriod");
    }
    for (fixed, field, key) in [
        (&cfg.entity, Field::Entity, "import.config.noEntity"),
        (&cfg.bu, Field::Bu, "import.config.noBu"),
        (&cfg.version, Field::Version, "import.config.noVersion"),
    ] {
        if fixed.is_none() && !has(field) {
            return Err(key);
        }
    }
    for field in [
        Field::AccountCode,
        Field::AccountLabel,
        Field::Period,
        Field::Entity,
        Field::Bu,
        Field::Partner,
        Field::Version,
    ] {
        if cfg.columns.iter().filter(|c| c.field == field).count() > 1 {
            return Err("import.config.duplicateField");
        }
    }
    Ok(())
}

/// A group code that follows the CGNC numbering: it extends its own CGNC
/// reference (6126 for 6126, 712411 for 7124), or has none. A sector
/// account numbered freely (61311 « Honoraires vacataires », reference
/// 6136) is not a CGNC number: 6131… (rents) must not fall into it.
fn numbered_like_cgnc(a: &Account) -> bool {
    a.cgnc_ref
        .as_deref()
        .is_none_or(|r| r.is_empty() || a.code.starts_with(r))
}

/// Group account recognised from the chart of accounts (CGNC numbering):
/// the longest posting (leaf) group code, numbered like the CGNC, that
/// starts the source code, then the longest CGNC reference of a single
/// posting account. An ambiguous reference (several group accounts share
/// it) recognises nothing.
fn recognise(leaves: &[&Account], source: &str) -> Option<String> {
    let source = source.trim();
    if source.is_empty() || !source.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if let Some(a) = leaves
        .iter()
        .filter(|a| !a.code.is_empty() && numbered_like_cgnc(a) && source.starts_with(a.code.as_str()))
        .max_by_key(|a| a.code.len())
    {
        return Some(a.code.clone());
    }
    let best = leaves
        .iter()
        .filter_map(|a| {
            a.cgnc_ref
                .as_deref()
                .filter(|r| !r.is_empty() && source.starts_with(r))
        })
        .map(str::len)
        .max()?;
    let mut hits = leaves.iter().filter(|a| {
        a.cgnc_ref
            .as_deref()
            .is_some_and(|r| r.len() == best && source.starts_with(r))
    });
    match (hits.next(), hits.next()) {
        (Some(a), None) => Some(a.code.clone()),
        _ => None,
    }
}

/// Mapping of each distinct (entity, code, label) to a group account:
/// the entity's rules first, then an identical group code, then the
/// recognition of the CGNC numbering (`recognise`).
fn map_lines(
    ctx: &ImportContext<'_>,
    lines: &BTreeSet<(String, String, String)>,
) -> HashMap<(String, String, String), Option<String>> {
    let accounts = &ctx.settings.accounts;
    let codes: BTreeSet<&str> = accounts.iter().map(|a| a.code.as_str()).collect();
    let parents: BTreeSet<&str> = accounts.iter().filter_map(|a| a.parent.as_deref()).collect();
    let leaves: Vec<&Account> = accounts
        .iter()
        .filter(|a| !parents.contains(a.code.as_str()))
        .collect();
    let mut by_entity: BTreeMap<&str, Vec<&(String, String, String)>> = BTreeMap::new();
    for l in lines {
        by_entity.entry(l.0.as_str()).or_default().push(l);
    }
    let mut out = HashMap::new();
    for (entity, list) in by_entity {
        let source: Vec<SourceLine> = list
            .iter()
            .map(|l| SourceLine {
                code: l.1.clone(),
                label: l.2.clone(),
            })
            .collect();
        let preview = mapping::preview(&ctx.settings.mapping_rules, entity, &source);
        for (l, m) in list.into_iter().zip(preview.lines) {
            let account = m
                .account
                .or_else(|| codes.contains(l.1.as_str()).then(|| l.1.clone()))
                .or_else(|| recognise(&leaves, &l.1));
            out.insert(l.clone(), account);
        }
    }
    out
}

/// Driver units as the « accounts » of a driver sheet: matched on their
/// code or their label (no mapping rules), case and accents ignored.
fn driver_lookup(drivers: &[DriverUnit]) -> Lookup {
    Lookup::new(drivers.iter().flat_map(|d| {
        [
            (d.code.as_str(), d.label_fr.as_str()),
            (d.code.as_str(), d.label_en.as_str()),
        ]
    }))
    .with_codes(drivers.iter().map(|d| d.code.as_str()))
}

fn driver_suggestions(drivers: &[DriverUnit], code: &str, label: &str) -> Vec<Suggestion> {
    let text = if label.is_empty() { code } else { label };
    let mut scored: Vec<(u32, &DriverUnit)> = drivers
        .iter()
        .map(|d| {
            (
                similarity(text, &d.label_fr).max(similarity(text, &d.label_en)),
                d,
            )
        })
        .filter(|(s, _)| *s >= 35)
        .collect();
    scored.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.code.cmp(&y.1.code)));
    scored
        .into_iter()
        .take(3)
        .map(|(score, d)| Suggestion {
            account: d.code.clone(),
            label_fr: d.label_fr.clone(),
            label_en: d.label_en.clone(),
            score,
        })
        .collect()
}

/// Class of the CGNC (first digit) of a numeric source code.
fn cgnc_class(code: &str) -> Option<char> {
    let code = code.trim();
    (!code.is_empty() && code.chars().all(|c| c.is_ascii_digit()))
        .then(|| code.chars().next())
        .flatten()
}

/// Class of a group account: the first digit of its CGNC reference, or of
/// its code when numeric; none for a free code (« REV »).
fn account_class(a: &Account) -> Option<char> {
    a.cgnc_ref
        .as_deref()
        .and_then(cgnc_class)
        .or_else(|| cgnc_class(&a.code))
}

/// Up to three group accounts for an unmapped line. A source code of class
/// 6 or 7 keeps to its CGNC class (a 6… charge is never offered a 7… product),
/// and the CGNC number comes first: a group account whose reference (or
/// CGNC-like code) starts the source code scores by the length of that
/// match; the label similarity breaks ties and ranks the others.
fn suggestions(accounts: &[Account], code: &str, label: &str) -> Vec<Suggestion> {
    // Amounts are posted on leaf accounts only: a parent is a subtotal.
    let is_parent = |a: &Account| {
        accounts
            .iter()
            .any(|b| b.parent.as_deref() == Some(a.code.as_str()))
    };
    let code = code.trim();
    // Only the classes of the group chart (charges and products) restrict:
    // a code numbered otherwise (an analytic 9…) keeps every account.
    let class = cgnc_class(code).filter(|c| matches!(c, '6' | '7'));
    let by_number = |a: &Account| {
        let mut matched = a
            .cgnc_ref
            .as_deref()
            .filter(|r| !r.is_empty() && code.starts_with(r))
            .map_or(0, str::len);
        if numbered_like_cgnc(a) && !a.code.is_empty() && code.starts_with(a.code.as_str()) {
            matched = matched.max(a.code.len());
        }
        matched
    };
    let mut scored: Vec<(u32, u32, u8, &Account)> = accounts
        .iter()
        .filter(|a| !is_parent(a))
        .filter(|a| class.is_none() || account_class(a).is_none_or(|c| Some(c) == class))
        .map(|a| {
            let words = similarity(label, &a.label_fr).max(similarity(label, &a.label_en));
            let matched = u32::try_from(by_number(a)).unwrap_or(0);
            let score = if matched > 0 {
                (60 + 8 * matched).min(99).max(words)
            } else {
                words
            };
            (score, words, a.level, a)
        })
        .filter(|(s, _, _, _)| *s >= 35)
        .collect();
    scored.sort_by(|x, y| {
        y.0.cmp(&x.0)
            .then(y.1.cmp(&x.1))
            .then(y.2.cmp(&x.2))
            .then(x.3.code.cmp(&y.3.code))
    });
    scored
        .into_iter()
        .take(3)
        .map(|(score, _, _, a)| Suggestion {
            account: a.code.clone(),
            label_fr: a.label_fr.clone(),
            label_en: a.label_en.clone(),
            score,
        })
        .collect()
}

/// Reads, maps and checks the rows of a sheet.
/// Row, BU, version, source code, period and partner of a fact.
type SideKey = (u32, String, String, String, String, Option<String>);

/// One fact per row, account and month: the debit and the credit of a
/// trial-balance row are netted, and a nil net is dropped.
fn merge_sides(records: Vec<Record>) -> Vec<Record> {
    let mut out: Vec<Record> = Vec::with_capacity(records.len());
    let mut at: HashMap<SideKey, usize> = HashMap::new();
    for rec in records {
        let key = (
            rec.row,
            rec.bu.clone(),
            rec.version.clone(),
            rec.source_code.clone(),
            rec.period.clone(),
            rec.partner.clone(),
        );
        match at.get(&key) {
            Some(&i) => out[i].cents += rec.cents,
            None => {
                at.insert(key, out.len());
                out.push(rec);
            }
        }
    }
    out.retain(|r| r.cents != 0);
    out
}

pub fn prepare(
    grid: &[Vec<String>],
    cfg: &ImportConfig,
    ctx: &ImportContext<'_>,
) -> Result<Prepared, ConfigError> {
    validate_config(cfg, grid.len())?;
    let mut issues = Issues {
        listed: Vec::new(),
        counts: BTreeMap::new(),
    };
    let col = |f: Field| cfg.columns.iter().find(|c| c.field == f).map(|c| c.index);
    let (c_code, c_label, c_period) = (
        col(Field::AccountCode),
        col(Field::AccountLabel),
        col(Field::Period),
    );
    let (c_entity, c_bu, c_partner, c_version) = (
        col(Field::Entity),
        col(Field::Bu),
        col(Field::Partner),
        col(Field::Version),
    );
    let amount_cols: Vec<_> = cfg.columns.iter().filter(|c| is_amount(c.field)).collect();
    let balance = amount_cols
        .iter()
        .any(|c| matches!(c.field, Field::Debit | Field::Credit));
    let mut balance_sheet_rows = 0u32;
    let mut uncoded_rows = 0u32;
    let used_cols: Vec<u32> = cfg
        .columns
        .iter()
        .filter(|c| c.field != Field::Ignore)
        .map(|c| c.index)
        .collect();

    let entities = Lookup::new(ctx.entities.iter().map(|e| (e.code.as_str(), e.name.as_str())))
        .with_codes(ctx.entities.iter().map(|e| e.code.as_str()));
    let bus = Lookup::new(ctx.bus.iter().map(|b| (b.code.as_str(), b.name.as_str())))
        .with_codes(ctx.bus.iter().map(|b| b.code.as_str()));
    let versions = Lookup::new(
        ctx.settings
            .versions
            .iter()
            .map(|v| (v.code.as_str(), v.label.as_str())),
    )
    .with_codes(ctx.settings.versions.iter().map(|v| v.code.as_str()));
    let drivers_mode = cfg.target == ImportTarget::Drivers;
    let driver_codes = driver_lookup(&ctx.settings.drivers);
    let driver_modes: HashMap<&str, &str> = ctx
        .settings
        .drivers
        .iter()
        .map(|d| (d.code.as_str(), d.agg_mode.as_str()))
        .collect();
    let fiscal: BTreeSet<String> = months(Label::Year, &cfg.start_period)
        .unwrap_or_default()
        .into_iter()
        .collect();

    // A fixed value must exist.
    let fixed =
        |value: &Option<String>, lookup: &Lookup, key: &'static str| -> Result<Option<String>, ConfigError> {
            value
                .as_ref()
                .map(|v| lookup.get(v).cloned().ok_or(key))
                .transpose()
        };
    let fixed_entity = fixed(&cfg.entity, &entities, "import.config.unknownEntity")?;
    let unallocated = cfg.bu.as_deref() == Some(super::UNALLOCATED);
    let fixed_bu = if unallocated {
        None
    } else {
        fixed(&cfg.bu, &bus, "import.config.unknownBu")?
    };
    let fixed_version = fixed(&cfg.version, &versions, "import.config.unknownVersion")?;

    let mut records = Vec::new();
    let mut positions: Vec<Record> = Vec::new();
    // Column kind of each record, to sign a trial balance once mapped.
    let mut sides: Vec<Field> = Vec::new();
    let mut rows_read = 0u32;
    let mut rows_ignored = 0u32;
    let mut file_total: Option<i64> = None;
    for r in (cfg.first_row - 1) as usize..cfg.last_row as usize {
        let row = u32::try_from(r + 1).unwrap_or(u32::MAX);
        let get = |c: Option<u32>| c.map_or("", |c| cell(grid, r, c));
        if used_cols.iter().all(|&c| cell(grid, r, c).is_empty()) {
            rows_ignored += 1;
            continue;
        }
        let (code, label) = (get(c_code), get(c_label));
        // Total rows are left aside; the last grand total is compared.
        if is_total(code) || is_total(label) {
            rows_ignored += 1;
            let f = fold(if label.is_empty() { code } else { label });
            if !f.starts_with("sous") && !f.starts_with("s/") {
                let values: Vec<i64> = amount_cols
                    .iter()
                    .filter_map(|c| parse_amount(cell(grid, r, c.index)).ok().flatten())
                    .collect();
                // A total row with no amount in the amount columns (e.g. only
                // in an ignored « Total » column) gives nothing to compare.
                // A trial balance totals debits and credits: nothing to compare.
                if !values.is_empty() && !balance {
                    file_total = Some(values.iter().sum());
                }
            }
            continue;
        }
        let position = balance && is_balance_sheet(code);
        if position {
            balance_sheet_rows += 1;
        }
        // A trial balance row with no account number (« RESULTAT », a
        // class heading) is a subtotal, not an account.
        if balance && c_code.is_some() && code.trim().is_empty() {
            rows_ignored += 1;
            uncoded_rows += 1;
            continue;
        }
        rows_read += 1;
        let mut resolve =
            |fixed: &Option<String>, column: Option<u32>, lookup: &Lookup, missing: &str, unknown: &str| {
                if let Some(v) = fixed {
                    return Some(v.clone());
                }
                let text = get(column);
                if text.is_empty() {
                    issues.push(Severity::Error, missing, Some(row), column, "");
                    return None;
                }
                let hit = lookup.get(text).cloned();
                if hit.is_none() {
                    issues.push(Severity::Error, unknown, Some(row), column, text);
                }
                hit
            };
        let entity = resolve(
            &fixed_entity,
            c_entity,
            &entities,
            "import.issues.noEntity",
            "import.issues.unknownEntity",
        );
        let bu = if unallocated {
            entity.as_deref().map(super::unallocated_bu)
        } else {
            resolve(
                &fixed_bu,
                c_bu,
                &bus,
                "import.issues.noBu",
                "import.issues.unknownBu",
            )
        };
        let version = resolve(
            &fixed_version,
            c_version,
            &versions,
            "import.issues.noVersion",
            "import.issues.unknownVersion",
        );
        let (Some(entity), Some(bu), Some(version)) = (entity, bu, version) else {
            continue;
        };
        if ctx.bus.iter().any(|b| b.code == bu && b.entity != entity) {
            issues.push(
                Severity::Error,
                "import.issues.buOtherEntity",
                Some(row),
                c_bu,
                &bu,
            );
            continue;
        }
        // A driver quantity has no partner entity.
        let c_partner = if drivers_mode { None } else { c_partner };
        let partner = match c_partner.map(|c| cell(grid, r, c)).filter(|s| !s.is_empty()) {
            None => None,
            Some(text) => match entities.get(text) {
                Some(p) if *p == entity => {
                    issues.push(
                        Severity::Error,
                        "import.issues.partnerSelf",
                        Some(row),
                        c_partner,
                        text,
                    );
                    continue;
                }
                Some(p) => Some(p.clone()),
                None => {
                    issues.push(
                        Severity::Error,
                        "import.issues.unknownPartner",
                        Some(row),
                        c_partner,
                        text,
                    );
                    continue;
                }
            },
        };
        let row_period = c_period.map(|c| cell(grid, r, c)).filter(|s| !s.is_empty());
        let row_months = match row_period {
            Some(text) => match parse_label(text).and_then(|l| months(l, &cfg.start_period)) {
                Some(m) => Some(m),
                None => {
                    issues.push(
                        Severity::Error,
                        "import.issues.badPeriod",
                        Some(row),
                        c_period,
                        text,
                    );
                    continue;
                }
            },
            None => None,
        };
        for c in &amount_cols {
            let raw = cell(grid, r, c.index);
            let cents = match parse_amount(raw) {
                Ok(Some(v)) if v != 0 => v,
                Ok(_) => continue,
                Err(AmountError::NotANumber) => {
                    issues.push(
                        Severity::Error,
                        "import.issues.notANumber",
                        Some(row),
                        Some(c.index),
                        raw,
                    );
                    continue;
                }
                Err(AmountError::TooLarge) => {
                    issues.push(
                        Severity::Error,
                        "import.issues.tooLarge",
                        Some(row),
                        Some(c.index),
                        raw,
                    );
                    continue;
                }
            };
            let (src_code, src_label) = if c.field == Field::AccountColumn {
                split_header(&c.header)
            } else {
                (code.to_owned(), label.to_owned())
            };
            if src_code.is_empty() && src_label.is_empty() {
                issues.push(
                    Severity::Error,
                    "import.issues.noAccount",
                    Some(row),
                    Some(c.index),
                    raw,
                );
                continue;
            }
            let periods = match (&c.period, &row_months) {
                (Some(l), _) => months(*l, &cfg.start_period).unwrap_or_default(),
                (None, Some(m)) => m.clone(),
                (None, None) => {
                    issues.push(Severity::Error, "import.issues.noPeriod", Some(row), c_period, "");
                    continue;
                }
            };
            if periods.iter().any(|p| !fiscal.contains(p)) {
                issues.push(
                    Severity::Warning,
                    "import.issues.outOfYear",
                    Some(row),
                    Some(c.index),
                    &periods.join(" "),
                );
            }
            // A balance-sheet balance is a position at the end of the period.
            if position {
                if let Some(last) = periods.last() {
                    positions.push(Record {
                        row,
                        entity: entity.clone(),
                        bu: bu.clone(),
                        version: version.clone(),
                        source_code: src_code.clone(),
                        source_label: src_label.clone(),
                        account: None,
                        partner: partner.clone(),
                        period: last.clone(),
                        cents: if c.field == Field::Credit { -cents } else { cents },
                    });
                }
                continue;
            }
            // A quarter, half-year or year is spread evenly over its months,
            // to the cent (largest remainder). A driver averaged or taken at
            // its last value (headcount, beds) is a level, not a flow: each
            // month carries the value of the period.
            let driver = if drivers_mode {
                driver_codes
                    .get(&src_code)
                    .or_else(|| driver_codes.get(&src_label))
                    .cloned()
            } else {
                None
            };
            let level = driver
                .as_deref()
                .and_then(|d| driver_modes.get(d))
                .is_some_and(|m| *m != "SUM");
            let parts: Vec<i64> = if level {
                vec![cents; periods.len()]
            } else {
                split_evenly(Money::from_cents(cents), periods.len())
                    .unwrap_or_default()
                    .into_iter()
                    .map(|m| m.cents())
                    .collect()
            };
            for (p, part) in periods.into_iter().zip(parts) {
                if part == 0 {
                    continue;
                }
                sides.push(c.field);
                records.push(Record {
                    row,
                    entity: entity.clone(),
                    bu: bu.clone(),
                    version: version.clone(),
                    source_code: src_code.clone(),
                    source_label: src_label.clone(),
                    account: driver.clone(),
                    partner: partner.clone(),
                    period: p,
                    cents: part,
                });
            }
        }
    }

    // Account mapping (step 6).
    let lines: BTreeSet<(String, String, String)> = records
        .iter()
        .map(|r| (r.entity.clone(), r.source_code.clone(), r.source_label.clone()))
        .collect();
    let mapped = if drivers_mode {
        // Already resolved row by row (the split depends on the driver).
        records
            .iter()
            .map(|r| {
                (
                    (r.entity.clone(), r.source_code.clone(), r.source_label.clone()),
                    r.account.clone(),
                )
            })
            .collect()
    } else {
        map_lines(ctx, &lines)
    };
    let natures: HashMap<&str, &str> = ctx
        .settings
        .accounts
        .iter()
        .map(|a| (a.code.as_str(), a.nature.as_str()))
        .collect();
    let mut unmapped: BTreeMap<(String, String, String), (BTreeSet<u32>, i64)> = BTreeMap::new();
    for (rec, side) in records.iter_mut().zip(&sides) {
        let key = (
            rec.entity.clone(),
            rec.source_code.clone(),
            rec.source_label.clone(),
        );
        rec.account = mapped.get(&key).cloned().flatten();
        let nature = rec.account.as_deref().and_then(|a| natures.get(a).copied());
        rec.cents = signed(*side, rec.cents, nature, &rec.source_code);
        if rec.account.is_none() {
            let slot = unmapped.entry(key).or_default();
            slot.0.insert(rec.row);
            slot.1 += rec.cents;
        }
    }
    if balance {
        records = merge_sides(records);
        positions = merge_sides(positions);
        if balance_sheet_rows > 0 {
            issues.push(
                Severity::Warning,
                "import.issues.balanceSheetKept",
                None,
                c_code,
                &balance_sheet_rows.to_string(),
            );
        }
        if uncoded_rows > 0 {
            issues.push(
                Severity::Warning,
                "import.issues.balanceNoCode",
                None,
                c_code,
                &uncoded_rows.to_string(),
            );
        }
    }
    // A driver quantity is never « à classer »: an unknown driver blocks.
    let block = drivers_mode || ctx.unmapped_policy != "TO_CLASSIFY";
    for ((_, code, label), (rows, _)) in &unmapped {
        let (severity, key) = if drivers_mode {
            (Severity::Error, "import.issues.unknownDriver")
        } else if block {
            (Severity::Error, "import.issues.unmapped")
        } else {
            (Severity::Warning, "import.issues.toClassify")
        };
        let first = rows.iter().next().copied();
        let text = if label.is_empty() {
            code.clone()
        } else {
            format!("{code} {label}")
        };
        issues.push(severity, key, first, c_code.or(c_label), text.trim());
    }

    // Controls (step 7).
    let accounts: HashMap<&str, &Account> = ctx
        .settings
        .accounts
        .iter()
        .map(|a| (a.code.as_str(), a))
        .collect();
    let bu_types: HashMap<&str, &str> = ctx
        .bus
        .iter()
        .map(|b| (b.code.as_str(), b.budget_type.as_str()))
        .collect();
    let mut warned_type = BTreeSet::new();
    let mut seen: HashMap<DuplicateKey<'_>, u32> = HashMap::new();
    let mut duplicate_rows = BTreeSet::new();
    for rec in &records {
        if let Some(a) = rec
            .account
            .as_deref()
            .filter(|_| !drivers_mode)
            .and_then(|a| accounts.get(a))
        {
            let bt = bu_types.get(rec.bu.as_str()).copied().unwrap_or("MIXTE");
            let odd =
                (a.nature == "PRODUIT" && bt == "CHARGES") || (a.nature == "CHARGE" && bt == "PRODUITS");
            if odd && warned_type.insert(rec.row) {
                issues.push(
                    Severity::Warning,
                    "import.issues.buType",
                    Some(rec.row),
                    c_bu,
                    &format!("{} · {}", rec.bu, a.code),
                );
            }
        }
        let key = (
            rec.entity.as_str(),
            rec.bu.as_str(),
            rec.version.as_str(),
            rec.source_code.as_str(),
            rec.source_label.as_str(),
            rec.partner.as_deref(),
            rec.period.as_str(),
        );
        match seen.get(&key) {
            Some(&other) if other != rec.row => {
                if duplicate_rows.insert(rec.row) {
                    issues.push(
                        Severity::Warning,
                        "import.issues.duplicate",
                        Some(rec.row),
                        c_code.or(c_label),
                        &format!("{other}"),
                    );
                }
            }
            _ => {
                seen.insert(key, rec.row);
            }
        }
    }
    for v in ctx.settings.versions.iter().filter(|v| v.locked) {
        if records.iter().any(|r| r.version == v.code) {
            issues.push(
                Severity::Error,
                "import.issues.lockedVersion",
                None,
                c_version,
                &v.code,
            );
        }
    }
    let imported_total: i64 = records.iter().map(|r| r.cents).sum();
    if let Some(t) = file_total.filter(|_| !drivers_mode) {
        if t != imported_total {
            issues.push(
                Severity::Warning,
                "import.issues.totalMismatch",
                None,
                None,
                &format!("{t} {imported_total}"),
            );
        }
    }

    // Preview (step 8): account × month.
    let periods: Vec<String> = records
        .iter()
        .map(|r| r.period.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let index: HashMap<&str, usize> = periods.iter().enumerate().map(|(i, p)| (p.as_str(), i)).collect();
    let driver_sort: HashMap<&str, (i32, &DriverUnit)> = ctx
        .settings
        .drivers
        .iter()
        .enumerate()
        .map(|(i, d)| (d.code.as_str(), (i32::try_from(i).unwrap_or(i32::MAX), d)))
        .collect();
    let mut by_account: BTreeMap<(i32, String), Vec<i64>> = BTreeMap::new();
    for rec in &records {
        let code = rec.account.clone().unwrap_or_default();
        let sort = if drivers_mode {
            driver_sort.get(code.as_str()).map_or(i32::MAX, |d| d.0)
        } else {
            accounts.get(code.as_str()).map_or(i32::MAX, |a| a.sort)
        };
        let values = by_account
            .entry((sort, code))
            .or_insert_with(|| vec![0; periods.len()]);
        if let Some(&i) = index.get(rec.period.as_str()) {
            values[i] += rec.cents;
        }
    }
    let mut totals = vec![0i64; periods.len()];
    let rows: Vec<PivotRow> = by_account
        .into_iter()
        .map(|((_, code), values)| {
            for (t, v) in totals.iter_mut().zip(&values) {
                *t += v;
            }
            let (label_fr, label_en) = if drivers_mode {
                driver_sort
                    .get(code.as_str())
                    .map_or_else(Default::default, |(_, d)| {
                        (d.label_fr.clone(), d.label_en.clone())
                    })
            } else {
                accounts
                    .get(code.as_str())
                    .map_or_else(Default::default, |a| (a.label_fr.clone(), a.label_en.clone()))
            };
            PivotRow {
                label_fr,
                label_en,
                total: values.iter().sum(),
                account: code,
                values,
            }
        })
        .collect();

    let set = |f: fn(&Record) -> &String| -> Vec<String> {
        records
            .iter()
            .chain(&positions)
            .map(|r| f(r).clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    };
    let check = ImportCheck {
        records: u32::try_from(records.len()).unwrap_or(u32::MAX),
        positions: u32::try_from(positions.len()).unwrap_or(u32::MAX),
        rows_read,
        rows_ignored,
        entities: set(|r| &r.entity),
        bus: set(|r| &r.bu),
        versions: set(|r| &r.version),
        unmapped: unmapped
            .into_iter()
            .map(|((entity, code, label), (rows, cents))| UnmappedLine {
                proposal: if drivers_mode {
                    None
                } else {
                    super::propose::proposal(&ctx.settings.accounts, &code)
                },
                suggestions: if drivers_mode {
                    driver_suggestions(&ctx.settings.drivers, &code, &label)
                } else {
                    suggestions(&ctx.settings.accounts, &code, &label)
                },
                entity,
                code,
                label,
                rows: u32::try_from(rows.len()).unwrap_or(u32::MAX),
                cents,
            })
            .collect(),
        blocking: issues.counts.keys().any(|(_, error)| *error),
        counts: issues
            .counts
            .iter()
            .map(|((key, error), count)| IssueCount {
                severity: if *error {
                    Severity::Error
                } else {
                    Severity::Warning
                },
                key: key.clone(),
                count: *count,
            })
            .collect(),
        issues: issues.listed,
        preview: Pivot {
            total: totals.iter().sum(),
            periods: periods.clone(),
            rows,
            totals,
        },
        periods,
        file_total,
        imported_total,
    };
    Ok(Prepared {
        check,
        records,
        positions,
    })
}

#[cfg(test)]
#[path = "prepare_tests.rs"]
mod tests;
