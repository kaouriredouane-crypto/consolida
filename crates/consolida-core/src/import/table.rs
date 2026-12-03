//! Import of reference tables from a sheet: exchange rates, entities and
//! business units (PRD §4, phase 2). One row per record, one column per
//! field; each row is validated like a record typed in the interface.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::number::parse_amount;
use super::period::{parse_label, Label};
use super::text::fold;
use super::MAX_LISTED_ISSUES;
use crate::project::model::{BusinessUnit, Entity, BUDGET_TYPES, BU_ROLES, SECTORS};
use crate::project::settings::{rate_key, Context, CurrencyRate, ProjectSettings, SettingRecord, RATE_TYPES};

/// What the sheet describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TableKind {
    Rates,
    Entities,
    Bus,
}

impl TableKind {
    /// Batch kind recorded in the list of imports.
    pub fn batch_kind(self) -> &'static str {
        match self {
            TableKind::Rates => "RATES",
            TableKind::Entities => "ENTITIES",
            TableKind::Bus => "BUS",
        }
    }
    /// Fields of this kind; the required ones first.
    pub fn fields(self) -> &'static [TableField] {
        use TableField as F;
        match self {
            TableKind::Rates => &[F::From, F::Rate, F::Period, F::To, F::RateType],
            TableKind::Entities => &[F::Code, F::Name, F::Sector, F::Currency, F::FyStart, F::Ownership],
            TableKind::Bus => &[F::Code, F::Name, F::Entity, F::BudgetType, F::Role, F::Owner],
        }
    }
    fn required(self) -> &'static [TableField] {
        use TableField as F;
        match self {
            TableKind::Rates => &[F::From, F::Rate, F::Period],
            TableKind::Entities => &[F::Code, F::Name],
            TableKind::Bus => &[F::Code, F::Name, F::Entity],
        }
    }
}

/// What a column holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TableField {
    Ignore,
    Code,
    Name,
    Sector,
    Currency,
    FyStart,
    Ownership,
    Entity,
    BudgetType,
    Role,
    Owner,
    From,
    To,
    Period,
    RateType,
    Rate,
}

/// Header texts recognised for each field (folded: no case, no accents).
fn synonyms(kind: TableKind, field: TableField) -> &'static [&'static str] {
    use TableField as F;
    match (kind, field) {
        (TableKind::Bus, F::Code) => &["code", "code bu", "code ub", "bu code", "bu", "ub"],
        (_, F::Code) => &["code", "code entite", "entite", "entity", "entity code"],
        (_, F::Name) => &["nom", "libelle", "intitule", "raison sociale", "name", "label"],
        (_, F::Sector) => &["secteur", "secteur d'activite", "sector"],
        (_, F::Currency) => &["devise", "monnaie", "currency"],
        (_, F::FyStart) => &[
            "debut d'exercice",
            "debut exercice",
            "mois de debut",
            "premier mois",
            "fiscal year start",
            "fy start",
        ],
        (_, F::Ownership) => &[
            "detention",
            "% detention",
            "pourcentage de detention",
            "participation",
            "ownership",
            "% ownership",
        ],
        (_, F::Entity) => &["entite", "code entite", "entity", "entity code", "societe"],
        (_, F::BudgetType) => &["type de budget", "type budget", "budget", "budget type", "type"],
        (_, F::Role) => &["role", "nature", "role de la bu"],
        (_, F::Owner) => &["responsable", "owner", "manager"],
        (_, F::From) => &["de", "devise", "devise source", "from", "currency", "monnaie"],
        (_, F::To) => &["vers", "a", "devise cible", "devise de consolidation", "to"],
        (_, F::Period) => &["periode", "mois", "date", "period", "month"],
        (_, F::RateType) => &["type", "type de taux", "rate type"],
        (_, F::Rate) => &["taux", "cours", "rate", "taux de change"],
        (_, F::Ignore) => &[],
    }
}

fn recognise(kind: TableKind, header: &str) -> TableField {
    let h = fold(header);
    let h = h.trim_end_matches([':', '*', ' ']);
    kind.fields()
        .iter()
        .copied()
        .find(|f| synonyms(kind, *f).contains(&h))
        .unwrap_or(TableField::Ignore)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TableColumn {
    /// 0-based column index.
    pub index: u32,
    pub header: String,
    pub field: TableField,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TableConfig {
    pub kind: TableKind,
    /// Row of the headers (from 1); the records follow it.
    pub header_row: u32,
    pub columns: Vec<TableColumn>,
}

/// One row read: the record it gives, or why it is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TableRow {
    pub row: u32,
    /// Code of the record (rate: `FROM/TO période type`).
    pub key: String,
    /// `CREATE`, `UPDATE` or `ERROR`.
    pub action: String,
    /// i18n key of the refusal.
    pub error: Option<String>,
    pub column: Option<u32>,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TableCheck {
    pub rows_read: u32,
    pub created: u32,
    pub updated: u32,
    pub errors: u32,
    /// Errors first, then the records (at most `MAX_LISTED_ISSUES`).
    pub rows: Vec<TableRow>,
    /// A refused row prevents the validation (nothing half-imported).
    pub blocking: bool,
}

/// Reference data the rows are checked against.
pub struct TableContext<'a> {
    pub settings: &'a ProjectSettings,
    pub entities: &'a [Entity],
    pub bus: &'a [BusinessUnit],
    /// Holding currency: target of the rates, default entity currency.
    pub currency: &'a str,
}

pub struct TablePrepared {
    pub check: TableCheck,
    pub records: Vec<TableRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableRecord {
    Rate(CurrencyRate),
    Entity(Entity),
    Bu(BusinessUnit),
}

/// Detects the header row (first of the first 20 rows with two known
/// headers) and the field of each column.
pub fn analyze_table(kind: TableKind, grid: &[Vec<String>]) -> TableConfig {
    let columns_of = |row: &[String]| -> Vec<TableColumn> {
        let mut seen = HashSet::new();
        row.iter()
            .enumerate()
            .map(|(i, h)| {
                let mut field = recognise(kind, h);
                if field != TableField::Ignore && !seen.insert(field) {
                    field = TableField::Ignore;
                }
                TableColumn {
                    index: u32::try_from(i).unwrap_or(u32::MAX),
                    header: h.trim().to_owned(),
                    field,
                }
            })
            .collect()
    };
    for (r, row) in grid.iter().enumerate().take(20) {
        let cols = columns_of(row);
        if cols.iter().filter(|c| c.field != TableField::Ignore).count() >= 2 {
            return TableConfig {
                kind,
                header_row: u32::try_from(r + 1).unwrap_or(u32::MAX),
                columns: cols,
            };
        }
    }
    TableConfig {
        kind,
        header_row: 1,
        columns: grid.first().map(|r| columns_of(r)).unwrap_or_default(),
    }
}

fn sector(text: &str) -> Option<String> {
    let f = fold(text);
    let code = f.to_ascii_uppercase().replace([' ', '-'], "_");
    if SECTORS.contains(&code.as_str()) {
        return Some(code);
    }
    let by_label = [
        ("enseignement superieur", "HIGHER_EDUCATION"),
        ("enseignement", "HIGHER_EDUCATION"),
        ("higher education", "HIGHER_EDUCATION"),
        ("education", "HIGHER_EDUCATION"),
        ("sante", "HEALTH"),
        ("health", "HEALTH"),
        ("healthcare", "HEALTH"),
        ("services", "SERVICES"),
        ("industrie", "INDUSTRY"),
        ("industry", "INDUSTRY"),
        ("commerce", "TRADE"),
        ("distribution", "TRADE"),
        ("trade", "TRADE"),
        ("immobilier", "REAL_ESTATE"),
        ("real estate", "REAL_ESTATE"),
        ("holding", "HOLDING"),
        ("autre", "OTHER"),
        ("other", "OTHER"),
    ];
    by_label
        .iter()
        .find(|(l, _)| *l == f)
        .map(|(_, c)| (*c).to_owned())
}

fn month_number(text: &str) -> Option<u32> {
    if let Ok(n) = text.trim().parse::<u32>() {
        return (1..=12).contains(&n).then_some(n);
    }
    match parse_label(text)? {
        Label::Month { month, .. } => Some(month),
        _ => None,
    }
}

/// « 100 », « 75,5 % », « 51% » → basis points.
fn ownership(text: &str) -> Option<i32> {
    let cleaned = text.replace('%', "");
    let v = parse_amount(&cleaned).ok().flatten()?;
    i32::try_from(v).ok().filter(|v| (0..=10_000).contains(v))
}

fn budget_type(text: &str) -> Option<String> {
    let f = fold(text);
    let code = match f.as_str() {
        "charges" | "charge" | "costs" | "cost" | "cout" | "couts" => "CHARGES",
        "produits" | "produit" | "revenue" | "revenues" | "recettes" => "PRODUITS",
        "mixte" | "mixed" | "mixte (charges et produits)" => "MIXTE",
        other => {
            return BUDGET_TYPES
                .contains(&other.to_ascii_uppercase().as_str())
                .then(|| other.to_ascii_uppercase())
        }
    };
    Some(code.to_owned())
}

fn role(text: &str) -> Option<String> {
    let f = fold(text);
    let code = match f.as_str() {
        "productive" | "productif" | "productrice" | "operationnelle" | "operational" => "PRODUCTIVE",
        "support" | "fonction support" | "soutien" => "SUPPORT",
        other => {
            return BU_ROLES
                .contains(&other.to_ascii_uppercase().as_str())
                .then(|| other.to_ascii_uppercase())
        }
    };
    Some(code.to_owned())
}

fn rate_type(text: &str) -> Option<String> {
    let f = fold(text);
    let code = match f.as_str() {
        "moyen" | "taux moyen" | "average" | "avg" | "moyenne" => "AVG",
        "cloture" | "taux de cloture" | "closing" | "close" | "fin de mois" => "CLOSE",
        "budget" | "taux budget" | "budgetaire" => "BUDGET",
        other => {
            return RATE_TYPES
                .contains(&other.to_ascii_uppercase().as_str())
                .then(|| other.to_ascii_uppercase())
        }
    };
    Some(code.to_owned())
}

fn period(text: &str) -> Result<String, &'static str> {
    match parse_label(text) {
        Some(Label::Month { month, year: Some(y) }) => Ok(format!("{y:04}-{month:02}")),
        Some(Label::Month { year: None, .. }) => Err("import.table.periodNoYear"),
        _ => Err("import.issues.badPeriod"),
    }
}

/// A cell refused: its i18n key and column.
type Refusal = (&'static str, Option<u32>);

/// Reads, validates and lists the rows of a reference sheet.
pub fn prepare_table(
    grid: &[Vec<String>],
    cfg: &TableConfig,
    ctx: &TableContext<'_>,
) -> Result<TablePrepared, &'static str> {
    let rows = u32::try_from(grid.len()).unwrap_or(u32::MAX);
    if cfg.header_row == 0 || cfg.header_row >= rows {
        return Err("import.config.zone");
    }
    let mut cols: BTreeMap<TableField, u32> = BTreeMap::new();
    for c in cfg.columns.iter().filter(|c| c.field != TableField::Ignore) {
        if !cfg.kind.fields().contains(&c.field) {
            return Err("import.table.wrongField");
        }
        if cols.insert(c.field, c.index).is_some() {
            return Err("import.config.duplicateField");
        }
    }
    if cfg.kind.required().iter().any(|f| !cols.contains_key(f)) {
        return Err("import.table.missingField");
    }
    let validation = Context {
        entities: ctx.entities,
        bus: ctx.bus,
        settings: ctx.settings,
    };
    let entities: HashMap<String, &Entity> = ctx.entities.iter().map(|e| (e.code.clone(), e)).collect();
    let bus: HashMap<&str, &BusinessUnit> = ctx.bus.iter().map(|b| (b.code.as_str(), b)).collect();
    let rates: HashSet<String> = ctx.settings.rates.iter().map(rate_key).collect();

    let mut check = TableCheck::default();
    let mut errors = Vec::new();
    let mut listed = Vec::new();
    let mut records = Vec::new();
    let mut keys_seen: HashMap<String, u32> = HashMap::new();
    // Within one sheet, each code (or rate) appears once.
    for (r, line) in grid.iter().enumerate().skip(cfg.header_row as usize) {
        let row = u32::try_from(r + 1).unwrap_or(u32::MAX);
        let get = |f: TableField| -> &str {
            cols.get(&f)
                .and_then(|&c| line.get(c as usize))
                .map_or("", |s| s.trim())
        };
        if cols
            .values()
            .all(|&c| line.get(c as usize).is_none_or(|s| s.trim().is_empty()))
        {
            continue;
        }
        check.rows_read += 1;
        let col = |f: TableField| cols.get(&f).copied();
        let built: Result<(String, bool, TableRecord), Refusal> = (|| {
            use TableField as F;
            match cfg.kind {
                TableKind::Rates => {
                    let from = get(F::From).to_ascii_uppercase();
                    let to = match get(F::To) {
                        "" => ctx.currency.to_owned(),
                        t => t.to_ascii_uppercase(),
                    };
                    let p = period(get(F::Period)).map_err(|k| (k, col(F::Period)))?;
                    let kind = match get(F::RateType) {
                        "" => "AVG".to_owned(),
                        t => rate_type(t).ok_or(("validation.rateType", col(F::RateType)))?,
                    };
                    let rate = CurrencyRate {
                        from,
                        to,
                        period: p,
                        rate_type: kind,
                        rate: get(F::Rate).replace([' ', '\u{a0}'], "").replace(',', "."),
                    };
                    validation
                        .validate(&SettingRecord::Rate(rate.clone()))
                        .map_err(|k| (k, col(F::Rate)))?;
                    let key = rate_key(&rate);
                    Ok((key.clone(), rates.contains(&key), TableRecord::Rate(rate)))
                }
                TableKind::Entities => {
                    let code = get(F::Code).to_ascii_uppercase();
                    let before = entities.get(&code).copied();
                    let mut e = before.cloned().unwrap_or(Entity {
                        code: code.clone(),
                        name: String::new(),
                        sector: "OTHER".into(),
                        currency: ctx.currency.to_owned(),
                        // The owner's group opens its fiscal year in July.
                        fy_start_month: 7,
                        ownership_bps: 10_000,
                        in_scope_from: None,
                        in_scope_to: None,
                        active: true,
                    });
                    e.name = get(F::Name).to_owned();
                    if !get(F::Sector).is_empty() {
                        e.sector = sector(get(F::Sector)).ok_or(("validation.sector", col(F::Sector)))?;
                    }
                    if !get(F::Currency).is_empty() {
                        e.currency = get(F::Currency).to_ascii_uppercase();
                    }
                    if !get(F::FyStart).is_empty() {
                        e.fy_start_month = month_number(get(F::FyStart))
                            .ok_or(("validation.fyStartMonth", col(F::FyStart)))?;
                    }
                    if !get(F::Ownership).is_empty() {
                        e.ownership_bps = ownership(get(F::Ownership))
                            .ok_or(("validation.ownership", col(F::Ownership)))?;
                    }
                    e.validate().map_err(|k| (k, col(F::Code)))?;
                    Ok((code, before.is_some(), TableRecord::Entity(e)))
                }
                TableKind::Bus => {
                    let code = get(F::Code).to_ascii_uppercase();
                    let before = bus.get(code.as_str()).copied();
                    let entity = get(F::Entity).to_ascii_uppercase();
                    if !entities.contains_key(&entity) {
                        return Err(("import.issues.unknownEntity", col(F::Entity)));
                    }
                    let mut b = before.cloned().unwrap_or(BusinessUnit {
                        code: code.clone(),
                        name: String::new(),
                        entity: entity.clone(),
                        budget_type: "MIXTE".into(),
                        role: "PRODUCTIVE".into(),
                        owner: String::new(),
                        active: true,
                    });
                    if before.is_some_and(|x| x.entity != entity) {
                        return Err(("import.table.buMoved", col(F::Entity)));
                    }
                    b.name = get(F::Name).to_owned();
                    if !get(F::BudgetType).is_empty() {
                        b.budget_type = budget_type(get(F::BudgetType))
                            .ok_or(("validation.budgetType", col(F::BudgetType)))?;
                    }
                    if !get(F::Role).is_empty() {
                        b.role = role(get(F::Role)).ok_or(("validation.buRole", col(F::Role)))?;
                    }
                    if !get(F::Owner).is_empty() {
                        b.owner = get(F::Owner).to_owned();
                    }
                    b.validate().map_err(|k| (k, col(F::Code)))?;
                    Ok((code, before.is_some(), TableRecord::Bu(b)))
                }
            }
        })();
        match built {
            Ok((key, exists, record)) => {
                if let Some(first) = keys_seen.insert(key.clone(), row) {
                    check.errors += 1;
                    errors.push(TableRow {
                        row,
                        key,
                        action: "ERROR".into(),
                        error: Some("import.table.duplicate".into()),
                        column: None,
                        value: first.to_string(),
                    });
                    continue;
                }
                if exists {
                    check.updated += 1;
                } else {
                    check.created += 1;
                }
                listed.push(TableRow {
                    row,
                    key,
                    action: if exists { "UPDATE" } else { "CREATE" }.into(),
                    error: None,
                    column: None,
                    value: String::new(),
                });
                records.push(record);
            }
            Err((key, column)) => {
                check.errors += 1;
                let value = column
                    .and_then(|c| line.get(c as usize))
                    .map(|s| s.chars().take(120).collect())
                    .unwrap_or_default();
                errors.push(TableRow {
                    row,
                    key: String::new(),
                    action: "ERROR".into(),
                    error: Some(key.into()),
                    column,
                    value,
                });
            }
        }
    }
    check.blocking = check.errors > 0;
    errors.extend(listed);
    errors.truncate(MAX_LISTED_ISSUES);
    check.rows = errors;
    Ok(TablePrepared { check, records })
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
