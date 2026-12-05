//! KPI file (PRD EX-K04): custom KPIs and the account groups they read, in
//! a documented JSON format (`docs/KPI_FILE.md`), exported from a project
//! and imported after a preview where the user chooses, for each KPI that
//! differs from the project, whether to replace it (decision of 05/12/2026).
//! Also the prepared web searches opened in the system browser.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{Context, CustomKpi, KpiGroup, ProjectSettings, SettingRecord};
use crate::consolidation::dashboard::{KpiDirection, SectorKpiUnit, DEFAULT_GROUPS};
use crate::consolidation::formula::{check, parse, FormulaError, Selector};

pub const KPI_FILE_FORMAT: &str = "consolida-kpi";
pub const KPI_FILE_VERSION: u32 = 1;
/// Largest file accepted (bytes) and largest number of KPIs and groups.
pub const MAX_KPI_FILE_BYTES: usize = 1_000_000;
pub const MAX_KPI_FILE_ITEMS: usize = 500;

/// Content of a KPI file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiFile {
    /// Always `consolida-kpi`.
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub kpis: Vec<CustomKpi>,
    #[serde(default)]
    pub groups: Vec<KpiGroup>,
}

/// Groups read by the formulas of `kpis`, with their current definition
/// (saved in the project, or the library default).
fn groups_read(settings: &ProjectSettings, kpis: &[CustomKpi]) -> Vec<KpiGroup> {
    let mut codes = BTreeSet::new();
    for k in kpis {
        if let Ok(expr) = parse(&k.formula) {
            for s in expr.selectors() {
                if let Selector::Group(g) = s {
                    codes.insert(g);
                }
            }
        }
    }
    codes
        .into_iter()
        .filter_map(|code| {
            settings
                .kpi_groups
                .iter()
                .find(|g| g.code == code)
                .cloned()
                .or_else(|| {
                    DEFAULT_GROUPS.iter().find(|g| g.code == code).map(|g| KpiGroup {
                        code: g.code.to_owned(),
                        label_fr: g.label_fr.to_owned(),
                        label_en: g.label_en.to_owned(),
                        members: g.members.iter().map(|m| (*m).to_owned()).collect(),
                    })
                })
        })
        .collect()
}

/// Every custom KPI of the project and the groups they read.
pub fn export_kpis(settings: &ProjectSettings) -> KpiFile {
    let mut kpis = settings.custom_kpis.clone();
    kpis.sort_by(|a, b| a.code.cmp(&b.code));
    KpiFile {
        format: KPI_FILE_FORMAT.to_owned(),
        version: KPI_FILE_VERSION,
        groups: groups_read(settings, &kpis),
        kpis,
    }
}

/// The blank model: one example KPI and one example group, to replace.
pub fn kpi_template() -> KpiFile {
    KpiFile {
        format: KPI_FILE_FORMAT.to_owned(),
        version: KPI_FILE_VERSION,
        kpis: vec![CustomKpi {
            code: "EXAMPLE_PAYROLL_SHARE".to_owned(),
            label_fr: "Exemple : poids de la masse salariale".to_owned(),
            label_en: "Example: payroll weight".to_owned(),
            sector: "ALL".to_owned(),
            unit: SectorKpiUnit::Percent,
            per: None,
            direction: KpiDirection::Down,
            formula: r#"SAFE_DIV(FAM("PERSONNEL"), FAM("REVENUE"))"#.to_owned(),
            reading_fr: "Part du chiffre d'affaires consacrée aux salaires.".to_owned(),
            reading_en: "Share of revenue spent on payroll.".to_owned(),
        }],
        groups: vec![KpiGroup {
            code: "EXAMPLE_GROUP".to_owned(),
            label_fr: "Exemple de groupe".to_owned(),
            label_en: "Example group".to_owned(),
            members: vec!["FAM:PERSONNEL".to_owned()],
        }],
    }
}

/// Position of an item of the file against the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum KpiImportStatus {
    /// Not in the project: added.
    New,
    /// Identical to the project: nothing to do.
    Same,
    /// Differs from the project: replaced only if the user chooses it.
    Different,
    /// Refused (reason in `error`): never imported.
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiImportItem {
    /// `true`: an account group; `false`: a KPI.
    pub is_group: bool,
    pub code: String,
    pub label_fr: String,
    pub label_en: String,
    pub formula: Option<String>,
    pub status: KpiImportStatus,
    /// i18n key of the reason of an invalid item.
    pub error: Option<String>,
    /// First problem of an invalid formula.
    pub formula_error: Option<FormulaError>,
}

impl KpiImportItem {
    /// Key used to choose the replacement of a different item.
    pub fn choice_key(&self) -> String {
        format!("{}:{}", if self.is_group { "GROUP" } else { "KPI" }, self.code)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiImportPreview {
    /// i18n key of a file that cannot be read at all.
    pub error: Option<String>,
    /// Groups first, then KPIs, in the order of the file.
    pub items: Vec<KpiImportItem>,
}

/// Reads and checks a KPI file.
pub fn read_kpi_file(text: &str) -> Result<KpiFile, &'static str> {
    if text.len() > MAX_KPI_FILE_BYTES {
        return Err("kpiFile.errors.tooLarge");
    }
    let file: KpiFile = serde_json::from_str(text).map_err(|_| "kpiFile.errors.unreadable")?;
    if file.format != KPI_FILE_FORMAT {
        return Err("kpiFile.errors.format");
    }
    if file.version != KPI_FILE_VERSION {
        return Err("kpiFile.errors.version");
    }
    if file.kpis.len() + file.groups.len() > MAX_KPI_FILE_ITEMS {
        return Err("kpiFile.errors.tooMany");
    }
    if file.kpis.is_empty() && file.groups.is_empty() {
        return Err("kpiFile.errors.empty");
    }
    Ok(file)
}

fn status<T: PartialEq>(current: Option<&T>, new: &T) -> KpiImportStatus {
    match current {
        None => KpiImportStatus::New,
        Some(c) if c == new => KpiImportStatus::Same,
        Some(_) => KpiImportStatus::Different,
    }
}

/// Each group and KPI of the file against the project. KPIs are checked
/// with the groups of the file added to the project.
pub fn preview_kpi_file(ctx: &Context<'_>, text: &str) -> KpiImportPreview {
    let file = match read_kpi_file(text) {
        Ok(f) => f,
        Err(key) => {
            return KpiImportPreview {
                error: Some(key.to_owned()),
                items: vec![],
            }
        }
    };
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    let mut merged = ctx.settings.clone();
    for g in &file.groups {
        let mut error = ctx
            .validate(&SettingRecord::KpiGroup(g.clone()))
            .err()
            .map(str::to_owned);
        if !seen.insert(format!("G:{}", g.code)) {
            error = Some("kpiFile.errors.duplicate".to_owned());
        }
        if error.is_none() {
            merged.kpi_groups.retain(|x| x.code != g.code);
            merged.kpi_groups.push(g.clone());
        }
        let current = ctx.settings.kpi_groups.iter().find(|x| x.code == g.code);
        items.push(KpiImportItem {
            is_group: true,
            code: g.code.clone(),
            label_fr: g.label_fr.clone(),
            label_en: g.label_en.clone(),
            formula: None,
            status: if error.is_some() {
                KpiImportStatus::Invalid
            } else {
                status(current, g)
            },
            error,
            formula_error: None,
        });
    }
    let with_groups = Context {
        entities: ctx.entities,
        bus: ctx.bus,
        settings: &merged,
    };
    for k in &file.kpis {
        let mut error = with_groups
            .validate(&SettingRecord::CustomKpi(k.clone()))
            .err()
            .map(str::to_owned);
        if !seen.insert(format!("K:{}", k.code)) {
            error = Some("kpiFile.errors.duplicate".to_owned());
        }
        let formula_error = parse(&k.formula)
            .and_then(|e| check(&e, &super::formula_known(&merged)))
            .err();
        let current = ctx.settings.custom_kpis.iter().find(|x| x.code == k.code);
        items.push(KpiImportItem {
            is_group: false,
            code: k.code.clone(),
            label_fr: k.label_fr.clone(),
            label_en: k.label_en.clone(),
            formula: Some(k.formula.clone()),
            status: if error.is_some() {
                KpiImportStatus::Invalid
            } else {
                status(current, k)
            },
            error,
            formula_error,
        });
    }
    KpiImportPreview { error: None, items }
}

/// Outcome of an import.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiImportReport {
    pub added: u32,
    pub replaced: u32,
    /// Identical, or different and kept as in the project.
    pub kept: u32,
    pub invalid: u32,
}

/// Google search on a prepared query (decision of 05/12/2026).
const SEARCH_URL: &str = "https://www.google.com/search?q=";

/// A prepared web search of best practices for a sector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiSearch {
    /// `fr` or `en`.
    pub lang: String,
    pub query: String,
    pub url: String,
}

/// Sector words of the prepared searches, in French and in English.
const SECTOR_WORDS: [(&str, &str, &str); 9] = [
    ("ALL", "groupe multi-activités", "multi-business group"),
    ("HIGHER_EDUCATION", "enseignement supérieur", "higher education"),
    ("HEALTH", "santé clinique", "healthcare clinic"),
    ("SERVICES", "services", "professional services"),
    ("INDUSTRY", "industrie", "manufacturing"),
    ("TRADE", "commerce distribution", "retail"),
    ("REAL_ESTATE", "immobilier", "real estate"),
    ("HOLDING", "holding", "holding company"),
    ("OTHER", "entreprise", "company"),
];

/// Query string encoding (`application/x-www-form-urlencoded`).
fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(char::from(b)),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The prepared searches of a sector (`ALL` for the whole group): sector +
/// « KPI » + « reporting » + « Big Four », in French and in English. The
/// only URLs the application opens in the system browser.
pub fn kpi_searches(sector: &str) -> Option<Vec<KpiSearch>> {
    let (_, fr, en) = SECTOR_WORDS.iter().find(|(code, ..)| *code == sector)?;
    let search = |lang: &str, query: String| KpiSearch {
        lang: lang.to_owned(),
        url: format!("{SEARCH_URL}{}", encode(&query)),
        query,
    };
    Some(vec![
        search("fr", format!("KPI reporting Big Four {fr}")),
        search("en", format!("{en} KPI reporting Big Four")),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepared_searches_are_fixed_google_urls() {
        let s = kpi_searches("HIGHER_EDUCATION").unwrap_or_default();
        assert_eq!(s.len(), 2);
        assert_eq!(
            s[0].url,
            "https://www.google.com/search?q=KPI+reporting+Big+Four+enseignement+sup%C3%A9rieur"
        );
        assert_eq!(s[1].query, "higher education KPI reporting Big Four");
        assert!(kpi_searches("javascript:alert(1)").is_none());
        for (code, ..) in SECTOR_WORDS {
            for x in kpi_searches(code).unwrap_or_default() {
                assert!(x.url.starts_with(SEARCH_URL));
                assert!(!x.url[SEARCH_URL.len()..].contains(['&', '#', '/', '?', ' ']));
            }
        }
    }

    #[test]
    fn a_file_is_refused_before_anything_is_read_into_the_project() {
        assert_eq!(read_kpi_file("{"), Err("kpiFile.errors.unreadable"));
        assert_eq!(
            read_kpi_file(r#"{"format":"other","version":1}"#),
            Err("kpiFile.errors.format")
        );
        assert_eq!(
            read_kpi_file(r#"{"format":"consolida-kpi","version":2}"#),
            Err("kpiFile.errors.version")
        );
        assert_eq!(
            read_kpi_file(r#"{"format":"consolida-kpi","version":1}"#),
            Err("kpiFile.errors.empty")
        );
        let big = " ".repeat(MAX_KPI_FILE_BYTES + 1);
        assert_eq!(read_kpi_file(&big), Err("kpiFile.errors.tooLarge"));
        let template = serde_json::to_string(&kpi_template()).unwrap_or_default();
        assert!(read_kpi_file(&template).is_ok());
    }
}
