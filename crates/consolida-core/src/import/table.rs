//! Import of reference tables from a sheet: exchange rates, entities and
//! business units (PRD §4, phase 2). One row per record, one column per
//! field; each row is validated like a record typed in the interface.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::number::parse_amount;
use super::period::{parse_label, Label};
use super::table_ifrs as ifrs_rows;
use super::table_invest as invest;
use super::table_links as links;
use super::table_receivables as recv;
use super::text::fold;
use super::MAX_LISTED_ISSUES;
use crate::assets::investment::Investment;
use crate::assets::{self, Asset, Method};
use crate::project::model::{BusinessUnit, Entity, BUDGET_TYPES, BU_ROLES, SECTORS};
use crate::project::service::BUDGET_KINDS;
use crate::project::settings::{rate_key, Context, CurrencyRate, ProjectSettings, SettingRecord, RATE_TYPES};
use crate::receivables::{AgedLine, LedgerEntry};

/// What the sheet describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TableKind {
    Rates,
    Entities,
    Bus,
    Assets,
    Investments,
    /// Customer ledger: invoices, credit notes and payments (v1.8.0).
    Receivables,
    /// Aged balance of the customers, computed elsewhere (v1.8.0).
    AgedReceivables,
    /// Register of the holding links (v1.9.0).
    Participations,
    /// Lease contracts, IFRS 16 (v1.9.1).
    Leases,
    /// Staff census, IAS 19 (v1.9.1).
    Employees,
}

impl TableKind {
    /// Batch kind recorded in the list of imports.
    pub fn batch_kind(self) -> &'static str {
        match self {
            TableKind::Rates => "RATES",
            TableKind::Entities => "ENTITIES",
            TableKind::Bus => "BUS",
            TableKind::Assets => "ASSETS",
            TableKind::Investments => "INVESTMENTS",
            TableKind::Receivables => "RECEIVABLES",
            TableKind::AgedReceivables => "AGED_RECEIVABLES",
            TableKind::Participations => "PARTICIPATIONS",
            TableKind::Leases => "LEASES",
            TableKind::Employees => "EMPLOYEES",
        }
    }
    /// Fields of this kind; the required ones first.
    pub fn fields(self) -> &'static [TableField] {
        use TableField as F;
        match self {
            TableKind::Rates => &[F::From, F::Rate, F::Period, F::To, F::RateType],
            TableKind::Entities => &[F::Code, F::Name, F::Sector, F::Currency, F::FyStart, F::Ownership],
            TableKind::Bus => &[F::Code, F::Name, F::Entity, F::BudgetType, F::Role, F::Owner],
            TableKind::Assets => &[
                F::Entity,
                F::Code,
                F::Name,
                F::Account,
                F::InService,
                F::Cost,
                F::Life,
                F::Method,
                F::DisposalDate,
                F::DisposalPrice,
            ],
            TableKind::Investments => &[
                F::Version,
                F::Entity,
                F::Code,
                F::Name,
                F::Account,
                F::InService,
                F::Cost,
                F::Life,
                F::Method,
                F::Vat,
                F::Schedule,
            ],
            TableKind::Receivables => &[
                F::Entity,
                F::Customer,
                F::Name,
                F::Piece,
                F::DocDate,
                F::Due,
                F::Amount,
                F::Debit,
                F::Credit,
                F::Letter,
            ],
            TableKind::AgedReceivables => &[
                F::Entity,
                F::Customer,
                F::Name,
                F::AsOf,
                F::NotDue,
                F::Days30,
                F::Days60,
                F::Days90,
                F::Days180,
                F::Days360,
                F::Over360,
                F::Total,
            ],
            TableKind::Participations => &[
                F::Holder,
                F::Subsidiary,
                F::Interest,
                F::Acquired,
                F::Control,
                F::Joint,
                F::Cost,
                F::Equity,
                F::GoodwillYears,
            ],
            TableKind::Leases => &[
                F::Entity,
                F::Code,
                F::Start,
                F::Months,
                F::Amount,
                F::Rate,
                F::Name,
                F::Frequency,
                F::Advance,
            ],
            TableKind::Employees => &[F::Entity, F::Code, F::Birth, F::Hire, F::Salary],
        }
    }
    fn required(self) -> &'static [TableField] {
        use TableField as F;
        match self {
            TableKind::Rates => &[F::From, F::Rate, F::Period],
            TableKind::Entities => &[F::Code, F::Name],
            TableKind::Bus => &[F::Code, F::Name, F::Entity],
            TableKind::Assets => &[F::Entity, F::Code, F::Name, F::Account, F::InService, F::Cost],
            TableKind::Investments => &[
                F::Version,
                F::Entity,
                F::Code,
                F::Name,
                F::Account,
                F::InService,
                F::Cost,
            ],
            TableKind::Receivables => &[F::Entity, F::Customer, F::DocDate],
            TableKind::AgedReceivables => &[F::Entity, F::Customer, F::AsOf],
            TableKind::Participations => &[F::Holder, F::Subsidiary, F::Interest, F::Acquired],
            TableKind::Leases => &[F::Entity, F::Code, F::Start, F::Months, F::Amount, F::Rate],
            TableKind::Employees => &[F::Entity, F::Code, F::Birth, F::Hire, F::Salary],
        }
    }
    /// At least one of these columns is needed.
    fn one_of(self) -> &'static [TableField] {
        use TableField as F;
        match self {
            TableKind::Receivables => &[F::Amount, F::Debit, F::Credit],
            TableKind::AgedReceivables => &recv::BUCKET_FIELDS,
            _ => &[],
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
    Account,
    InService,
    Cost,
    Life,
    Method,
    DisposalDate,
    DisposalPrice,
    Version,
    Vat,
    Schedule,
    Customer,
    Piece,
    DocDate,
    Due,
    Amount,
    Debit,
    Credit,
    Letter,
    AsOf,
    NotDue,
    Days30,
    Days60,
    Days90,
    Days180,
    Days360,
    Over360,
    Total,
    Holder,
    Subsidiary,
    Interest,
    Control,
    Joint,
    Acquired,
    Equity,
    GoodwillYears,
    Start,
    Months,
    Frequency,
    Advance,
    Birth,
    Hire,
    Salary,
}

/// Header texts recognised for each field (folded: no case, no accents).
fn synonyms(kind: TableKind, field: TableField) -> &'static [&'static str] {
    use TableField as F;
    if kind == TableKind::Participations {
        return links::synonyms(field);
    }
    if matches!(kind, TableKind::Leases | TableKind::Employees) {
        return ifrs_rows::synonyms(kind, field);
    }
    match (kind, field) {
        (_, F::Customer) => &[
            "client",
            "code client",
            "n° client",
            "numero client",
            "compte client",
            "compte",
            "tiers",
            "code tiers",
            "etudiant",
            "code etudiant",
            "matricule",
            "customer",
            "customer code",
            "customer id",
        ],
        (TableKind::Receivables | TableKind::AgedReceivables, F::Name) => &[
            "nom",
            "nom du client",
            "nom client",
            "raison sociale",
            "intitule client",
            "intitule du compte",
            "customer name",
            "name",
        ],
        (_, F::Piece) => &[
            "piece",
            "n° piece",
            "n° de piece",
            "numero de piece",
            "reference",
            "ref",
            "document",
            "n° facture",
            "numero de facture",
            "facture",
            "document number",
            "invoice",
            "invoice number",
        ],
        (_, F::DocDate) => &[
            "date",
            "date piece",
            "date de piece",
            "date facture",
            "date d'ecriture",
            "date comptable",
            "document date",
            "invoice date",
        ],
        (_, F::Due) => &["echeance", "date d'echeance", "date echeance", "due date", "due"],
        (_, F::Amount) => &["montant", "montant ttc", "solde", "amount", "balance"],
        (_, F::Debit) => &["debit", "montant debit"],
        (_, F::Credit) => &["credit", "montant credit"],
        (_, F::Letter) => &["lettrage", "code lettrage", "lettre", "matching", "match code"],
        (_, F::AsOf) => &[
            "date d'arrete",
            "arrete",
            "arrete au",
            "date de la balance",
            "date",
            "as of",
            "as-of date",
        ],
        (_, F::NotDue) => &["non echu", "non echus", "a echoir", "not due", "current"],
        (_, F::Days30) => &[
            "0-30",
            "1-30",
            "0 - 30",
            "1 - 30",
            "0-30 jours",
            "1-30 jours",
            "0 a 30 jours",
            "1 a 30 jours",
            "30 jours",
            "1-30 days",
        ],
        (_, F::Days60) => &[
            "31-60",
            "31 - 60",
            "31-60 jours",
            "31 a 60 jours",
            "60 jours",
            "31-60 days",
        ],
        (_, F::Days90) => &[
            "61-90",
            "61 - 90",
            "61-90 jours",
            "61 a 90 jours",
            "90 jours",
            "61-90 days",
        ],
        (_, F::Days180) => &[
            "91-180",
            "91 - 180",
            "91-180 jours",
            "91 a 180 jours",
            "180 jours",
            "91-180 days",
        ],
        (_, F::Days360) => &[
            "181-360",
            "181 - 360",
            "181-360 jours",
            "181 a 360 jours",
            "181-365",
            "360 jours",
            "181-360 days",
        ],
        (_, F::Over360) => &[
            "> 360",
            ">360",
            "+360",
            "360+",
            "> 360 jours",
            "plus de 360 jours",
            "> 1 an",
            "plus d'un an",
            "over 360",
            "over 360 days",
        ],
        (_, F::Total) => &["total", "total du", "encours", "solde total", "total due"],
        (TableKind::Assets | TableKind::Investments, F::Code) => &[
            "code",
            "code immobilisation",
            "code du bien",
            "numero",
            "n° immobilisation",
            "numero d'immobilisation",
            "asset code",
            "asset",
            "code projet",
            "code du projet",
            "project code",
            "project",
        ],
        (TableKind::Assets | TableKind::Investments, F::Name) => &[
            "libelle",
            "designation",
            "intitule",
            "description",
            "nom",
            "label",
        ],
        (_, F::Account) => &[
            "compte",
            "compte cgnc",
            "compte d'immobilisation",
            "account",
            "n° compte",
        ],
        (_, F::InService) => &[
            "date de mise en service",
            "mise en service",
            "date d'acquisition",
            "date acquisition",
            "date",
            "in service",
            "acquisition date",
        ],
        (TableKind::Investments, F::Cost) => &[
            "montant ht",
            "amount excl. vat",
            "cost excl. vat",
            "cout ht",
            "montant hors taxes",
            "valeur d'origine",
            "montant",
            "cout",
            "cost",
            "amount",
        ],
        (_, F::Version) => &["version", "version budgetaire", "budget"],
        (_, F::Vat) => &["tva", "taux de tva", "taux tva", "vat", "vat rate"],
        (_, F::Schedule) => &[
            "echeancier",
            "echeancier de paiement",
            "paiements",
            "schedule",
            "payments",
        ],
        (_, F::Cost) => &[
            "valeur d'origine",
            "valeur brute",
            "valeur d'acquisition",
            "cout d'acquisition",
            "montant",
            "cost",
            "gross value",
        ],
        (_, F::Life) => &[
            "duree",
            "duree (ans)",
            "duree d'utilisation",
            "duree en annees",
            "life",
            "useful life",
        ],
        (_, F::Method) => &["mode", "mode d'amortissement", "methode", "method"],
        (_, F::DisposalDate) => &["date de cession", "cession", "date de sortie", "disposal date"],
        (_, F::DisposalPrice) => &["prix de cession", "prix de vente", "disposal price"],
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
        (
            _,
            F::Ignore
            | F::Holder
            | F::Subsidiary
            | F::Interest
            | F::Control
            | F::Joint
            | F::Acquired
            | F::Equity
            | F::GoodwillYears
            | F::Start
            | F::Months
            | F::Frequency
            | F::Advance
            | F::Birth
            | F::Hire
            | F::Salary,
        ) => &[],
    }
}

pub(super) fn recognise(kind: TableKind, header: &str) -> TableField {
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
    /// Register of fixed assets (rows already there are updated).
    pub register: &'a [Asset],
    /// Planned investments (rows already there are updated).
    pub planned: &'a [Investment],
    /// Customer data already imported: `L|entity` (ledger) and
    /// `A|entity|date` (aged balance), replaced by a new import.
    pub receivables: &'a HashSet<String>,
    /// Register of the holding links (rows already there are updated).
    pub participations: &'a [crate::statutory::Link],
    /// Keys of the IFRS registers already there: `L|entity|code` (leases)
    /// and `E|entity|code` (employees).
    pub ifrs_keys: &'a HashSet<String>,
    /// Entities the user may write to; `None`: all.
    pub editable: Option<&'a HashSet<String>>,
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
    Asset(Asset),
    Investment(Investment),
    LedgerEntry {
        entity: String,
        name: String,
        entry: LedgerEntry,
    },
    AgedLine {
        entity: String,
        date: String,
        name: String,
        line: AgedLine,
    },
    Link(crate::statutory::Link),
    Lease(crate::ifrs::Lease),
    Employee(crate::ifrs::Employee),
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
pub(super) fn ownership(text: &str) -> Option<i32> {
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

/// `2025-04-15`, `15/04/2025`, `15-04-2025` or an Excel serial day.
pub(super) fn asset_date(text: &str) -> Option<String> {
    let t = text.trim();
    if let Some(d) = assets::day(t.get(..10).unwrap_or(t)) {
        return Some(assets::date(d));
    }
    let parts: Vec<&str> = t.split(['/', '-', '.']).collect();
    if let [d, m, y] = parts.as_slice() {
        if y.len() == 4 {
            let iso = format!("{y}-{:0>2}-{:0>2}", m, d);
            return assets::day(&iso).map(assets::date);
        }
    }
    let serial: i64 = t.parse().ok()?;
    // Excel counts from 1899-12-30 (day 25 569 before 1970-01-01).
    (10_000..=110_000)
        .contains(&serial)
        .then(|| assets::date(serial - 25_569))
}

/// « 5 », « 5 ans », « 2,5 », « 60 mois », « 60 months » → months.
fn life_months(text: &str) -> Option<i32> {
    let f = fold(text);
    let (number, months) = if let Some(n) = f.strip_suffix("mois").or_else(|| f.strip_suffix("months")) {
        (n.trim().to_owned(), true)
    } else {
        let n = f
            .trim_end_matches("years")
            .trim_end_matches("year")
            .trim_end_matches("annees")
            .trim_end_matches("ans")
            .trim_end_matches("an");
        (n.trim().to_owned(), false)
    };
    let hundredths = parse_amount(&number).ok().flatten()?;
    let months_x100 = if months { hundredths } else { hundredths * 12 };
    (months_x100 % 100 == 0)
        .then(|| i32::try_from(months_x100 / 100).ok())
        .flatten()
        .filter(|m| *m > 0)
}

fn method(text: &str) -> Option<Method> {
    match fold(text).as_str() {
        "lineaire" | "linear" | "l" | "constant" => Some(Method::Linear),
        "degressif" | "declining" | "d" | "degressive" => Some(Method::Declining),
        "non amortissable" | "aucun" | "none" | "n" | "sans" | "non amortie" => Some(Method::None),
        _ => None,
    }
}

/// A cell refused: its i18n key and column.
type Refusal = (&'static str, Option<u32>);

/// The column of an asset refusal.
fn asset_column(k: &str, col: &dyn Fn(TableField) -> Option<u32>) -> Option<u32> {
    use TableField as F;
    match k {
        "assets.errors.account" | "assets.errors.notDepreciable" => col(F::Account),
        "assets.errors.life" | "assets.errors.declining" => col(F::Life),
        "assets.errors.cost" => col(F::Cost),
        "assets.errors.label" => col(F::Name),
        "assets.errors.inService" => col(F::InService),
        "assets.errors.disposalDate" => col(F::DisposalDate),
        "assets.errors.disposalPrice" => col(F::DisposalPrice),
        _ => col(F::Code),
    }
}

/// Reads and validates the asset fields of a row.
fn read_asset<'g>(
    entity: &str,
    get: &dyn Fn(TableField) -> &'g str,
    col: &dyn Fn(TableField) -> Option<u32>,
) -> Result<Asset, Refusal> {
    use TableField as F;
    let account: String = get(F::Account).chars().filter(char::is_ascii_digit).collect();
    let account = account.trim_end_matches('0').to_owned();
    let account = if account.len() < 4 {
        format!("{account:0<4}")
    } else {
        account
    };
    let in_service = asset_date(get(F::InService)).ok_or(("assets.errors.inService", col(F::InService)))?;
    let cost = parse_amount(get(F::Cost))
        .ok()
        .flatten()
        .ok_or(("assets.errors.cost", col(F::Cost)))?;
    let depreciable = assets::depreciation_account(&account).is_some();
    let m = match get(F::Method) {
        "" if depreciable => Method::Linear,
        "" => Method::None,
        t => method(t).ok_or(("assets.errors.method", col(F::Method)))?,
    };
    let life = match get(F::Life) {
        "" if m == Method::None => 0,
        "" => return Err(("assets.errors.life", col(F::Life))),
        t => life_months(t).ok_or(("assets.errors.life", col(F::Life)))?,
    };
    let disposal_date = match get(F::DisposalDate) {
        "" => None,
        t => Some(asset_date(t).ok_or(("assets.errors.disposalDate", col(F::DisposalDate)))?),
    };
    let disposal_price = match get(F::DisposalPrice) {
        "" => None,
        t => Some(
            parse_amount(t)
                .ok()
                .flatten()
                .ok_or(("assets.errors.disposalPrice", col(F::DisposalPrice)))?,
        ),
    };
    let a = Asset {
        entity: entity.to_owned(),
        code: get(F::Code).to_owned(),
        label: get(F::Name).to_owned(),
        account,
        in_service,
        cost,
        life_months: life,
        method: m,
        disposal_price: disposal_price.or(disposal_date.as_ref().map(|_| 0)),
        disposal_date,
    };
    a.validate().map_err(|k| (k, asset_column(k, col)))?;
    Ok(a)
}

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
    let one_of = cfg.kind.one_of();
    if !one_of.is_empty() && !one_of.iter().any(|f| cols.contains_key(f)) {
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
    let register: HashSet<(String, String)> = ctx
        .register
        .iter()
        .map(|a| (a.entity.clone(), a.code.clone()))
        .collect();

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
                TableKind::Assets => {
                    let entity = get(F::Entity).to_ascii_uppercase();
                    if !entities.contains_key(&entity) {
                        return Err(("import.issues.unknownEntity", col(F::Entity)));
                    }
                    if ctx.editable.is_some_and(|e| !e.contains(&entity)) {
                        return Err(("import.issues.outOfScope", col(F::Entity)));
                    }
                    let a = read_asset(&entity, &get, &col)?;
                    let exists = register.contains(&(entity.clone(), a.code.clone()));
                    Ok((format!("{entity} {}", a.code), exists, TableRecord::Asset(a)))
                }
                TableKind::Receivables | TableKind::AgedReceivables => {
                    let entity = get(F::Entity).to_ascii_uppercase();
                    if !entities.contains_key(&entity) {
                        return Err(("import.issues.unknownEntity", col(F::Entity)));
                    }
                    if ctx.editable.is_some_and(|e| !e.contains(&entity)) {
                        return Err(("import.issues.outOfScope", col(F::Entity)));
                    }
                    let (key, record) = recv::read(cfg.kind, &entity, row, &get, &col)?;
                    let exists = match &record {
                        TableRecord::AgedLine { date, .. } => {
                            ctx.receivables.contains(&format!("A|{entity}|{date}"))
                        }
                        _ => ctx.receivables.contains(&format!("L|{entity}")),
                    };
                    // A ledger repeats its keys (one invoice, several due dates).
                    let key = if cfg.kind == TableKind::Receivables {
                        format!("{key} #{row}")
                    } else {
                        key
                    };
                    Ok((key, exists, record))
                }
                TableKind::Participations => {
                    let (key, record) = links::read(&|c| entities.contains_key(c), &get, &col)?;
                    let exists = match &record {
                        TableRecord::Link(l) => ctx
                            .participations
                            .iter()
                            .any(|p| p.holder == l.holder && p.subsidiary == l.subsidiary),
                        _ => false,
                    };
                    Ok((key, exists, record))
                }
                TableKind::Leases | TableKind::Employees => {
                    let entity = get(F::Entity).to_ascii_uppercase();
                    if !entities.contains_key(&entity) {
                        return Err(("import.issues.unknownEntity", col(F::Entity)));
                    }
                    if ctx.editable.is_some_and(|e| !e.contains(&entity)) {
                        return Err(("import.issues.outOfScope", col(F::Entity)));
                    }
                    let (key, record) = ifrs_rows::read(cfg.kind, &entity, &get, &col)?;
                    let tag = if cfg.kind == TableKind::Leases { "L" } else { "E" };
                    let code = match &record {
                        TableRecord::Lease(l) => l.code.as_str(),
                        TableRecord::Employee(e) => e.code.as_str(),
                        _ => "",
                    };
                    let exists = ctx.ifrs_keys.contains(&format!("{tag}|{entity}|{code}"));
                    Ok((key, exists, record))
                }
                TableKind::Investments => {
                    let entity = get(F::Entity).to_ascii_uppercase();
                    if !entities.contains_key(&entity) {
                        return Err(("import.issues.unknownEntity", col(F::Entity)));
                    }
                    if ctx.editable.is_some_and(|e| !e.contains(&entity)) {
                        return Err(("import.issues.outOfScope", col(F::Entity)));
                    }
                    let version = get(F::Version).to_owned();
                    let v = ctx
                        .settings
                        .versions
                        .iter()
                        .find(|v| v.code == version)
                        .ok_or(("investments.errors.version", col(F::Version)))?;
                    if !BUDGET_KINDS.contains(&v.kind.as_str()) {
                        return Err(("investments.errors.version", col(F::Version)));
                    }
                    if v.locked {
                        return Err(("import.errors.locked", col(F::Version)));
                    }
                    let a = read_asset(&entity, &get, &col)?;
                    let vat_bps = match get(F::Vat) {
                        "" => None,
                        t => Some(invest::vat(t).ok_or(("investments.errors.vat", col(F::Vat)))?),
                    };
                    let schedule = invest::schedule(get(F::Schedule))
                        .ok_or(("investments.errors.schedule", col(F::Schedule)))?;
                    let inv = Investment {
                        version: version.clone(),
                        entity: entity.clone(),
                        code: a.code,
                        label: a.label,
                        account: a.account,
                        in_service: a.in_service,
                        cost: a.cost,
                        life_months: a.life_months,
                        method: a.method,
                        vat_bps,
                        schedule,
                    };
                    inv.validate().map_err(|k| {
                        let c = match k {
                            "investments.errors.vat" => col(F::Vat),
                            "investments.errors.schedule" | "investments.errors.scheduleTotal" => {
                                col(F::Schedule)
                            }
                            _ => asset_column(k, &col),
                        };
                        (k, c)
                    })?;
                    let exists = ctx
                        .planned
                        .iter()
                        .any(|p| p.version == version && p.entity == entity && p.code == inv.code);
                    Ok((
                        format!("{version} {entity} {}", inv.code),
                        exists,
                        TableRecord::Investment(inv),
                    ))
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
    if cfg.kind == TableKind::Participations && check.errors == 0 {
        let mut merged: Vec<crate::statutory::Link> = ctx.participations.to_vec();
        for r in &records {
            if let TableRecord::Link(l) = r {
                merged.retain(|p| !(p.holder == l.holder && p.subsidiary == l.subsidiary));
                merged.push(l.clone());
            }
        }
        let codes: Vec<String> = ctx.entities.iter().map(|e| e.code.clone()).collect();
        if let Err(e) = crate::statutory::validate(&codes, &merged) {
            check.errors += 1;
            errors.push(TableRow {
                row: 0,
                key: String::new(),
                action: "ERROR".into(),
                error: Some(e.key().into()),
                column: None,
                value: e.to_string(),
            });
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
