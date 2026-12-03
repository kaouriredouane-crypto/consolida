//! Templates (EX-P11, EX-P21): charts of accounts and driver units that
//! are imported into a project, then modified.

use serde::{Deserialize, Serialize};

use super::{Account, DriverUnit};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ChartTemplate {
    /// « CGNC simplifié (classes 6 et 7) ».
    CgncSimplified,
    HigherEducation,
    Clinic,
    /// « Générique international ».
    GenericInternational,
}

impl ChartTemplate {
    pub const ALL: [ChartTemplate; 4] = [
        ChartTemplate::CgncSimplified,
        ChartTemplate::HigherEducation,
        ChartTemplate::Clinic,
        ChartTemplate::GenericInternational,
    ];
}

/// (code, parent, label fr, label en, nature, family, CGNC reference).
type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

const P: &str = "PRODUIT";
const C: &str = "CHARGE";

const CGNC: &[Row] = &[
    (
        "71",
        "",
        "Produits d'exploitation",
        "Operating income",
        P,
        "REVENUE",
        "71",
    ),
    (
        "711",
        "71",
        "Ventes de marchandises",
        "Sales of goods",
        P,
        "REVENUE",
        "711",
    ),
    (
        "712",
        "71",
        "Ventes de biens et services produits",
        "Sales of products and services",
        P,
        "REVENUE",
        "712",
    ),
    (
        "7121",
        "712",
        "Ventes de biens produits",
        "Sales of manufactured goods",
        P,
        "REVENUE",
        "7121",
    ),
    (
        "7124",
        "712",
        "Ventes de services produits",
        "Sales of services",
        P,
        "REVENUE",
        "7124",
    ),
    (
        "713",
        "71",
        "Variation de stocks de produits",
        "Change in inventories",
        P,
        "OTHER_INCOME",
        "713",
    ),
    (
        "714",
        "71",
        "Immobilisations produites par l'entreprise",
        "Own work capitalised",
        P,
        "OTHER_INCOME",
        "714",
    ),
    (
        "716",
        "71",
        "Subventions d'exploitation",
        "Operating grants",
        P,
        "OTHER_INCOME",
        "716",
    ),
    (
        "718",
        "71",
        "Autres produits d'exploitation",
        "Other operating income",
        P,
        "OTHER_INCOME",
        "718",
    ),
    (
        "719",
        "71",
        "Reprises d'exploitation",
        "Operating write-backs",
        P,
        "OTHER_INCOME",
        "719",
    ),
    (
        "61",
        "",
        "Charges d'exploitation",
        "Operating expenses",
        C,
        "EXTERNAL",
        "61",
    ),
    (
        "611",
        "61",
        "Achats revendus de marchandises",
        "Cost of goods sold",
        C,
        "PURCHASES",
        "611",
    ),
    (
        "612",
        "61",
        "Achats consommés de matières et fournitures",
        "Materials and supplies consumed",
        C,
        "PURCHASES",
        "612",
    ),
    (
        "6121",
        "612",
        "Achats de matières premières",
        "Raw materials",
        C,
        "PURCHASES",
        "6121",
    ),
    (
        "6125",
        "612",
        "Achats non stockés de matières et fournitures",
        "Non-stocked supplies",
        C,
        "PURCHASES",
        "6125",
    ),
    (
        "613",
        "61",
        "Autres charges externes",
        "Other external expenses",
        C,
        "EXTERNAL",
        "613",
    ),
    (
        "6131",
        "613",
        "Locations et charges locatives",
        "Rent and service charges",
        C,
        "EXTERNAL",
        "6131",
    ),
    (
        "6133",
        "613",
        "Entretien et réparations",
        "Maintenance and repairs",
        C,
        "EXTERNAL",
        "6133",
    ),
    (
        "6134",
        "613",
        "Primes d'assurances",
        "Insurance premiums",
        C,
        "EXTERNAL",
        "6134",
    ),
    (
        "6136",
        "613",
        "Rémunérations du personnel extérieur et honoraires",
        "External staff and fees",
        C,
        "EXTERNAL",
        "6136",
    ),
    ("6142", "613", "Transports", "Transport", C, "EXTERNAL", "6142"),
    (
        "6145",
        "613",
        "Frais postaux et de télécommunications",
        "Postage and telecommunications",
        C,
        "EXTERNAL",
        "6145",
    ),
    (
        "616",
        "61",
        "Impôts et taxes",
        "Taxes and duties",
        C,
        "TAXES",
        "616",
    ),
    (
        "617",
        "61",
        "Charges de personnel",
        "Personnel expenses",
        C,
        "PERSONNEL",
        "617",
    ),
    (
        "6171",
        "617",
        "Rémunérations du personnel",
        "Salaries",
        C,
        "PERSONNEL",
        "6171",
    ),
    (
        "6174",
        "617",
        "Charges sociales",
        "Social charges",
        C,
        "PERSONNEL",
        "6174",
    ),
    (
        "618",
        "61",
        "Autres charges d'exploitation",
        "Other operating expenses",
        C,
        "OTHER_EXPENSES",
        "618",
    ),
    (
        "619",
        "61",
        "Dotations d'exploitation",
        "Depreciation and provisions",
        C,
        "DEPRECIATION",
        "619",
    ),
    (
        "73",
        "",
        "Produits financiers",
        "Financial income",
        P,
        "FINANCIAL",
        "73",
    ),
    (
        "732",
        "73",
        "Produits des titres de participation",
        "Income from investments",
        P,
        "FINANCIAL",
        "732",
    ),
    (
        "733",
        "73",
        "Gains de change",
        "Foreign exchange gains",
        P,
        "FINANCIAL",
        "733",
    ),
    (
        "738",
        "73",
        "Intérêts et autres produits financiers",
        "Interest and other financial income",
        P,
        "FINANCIAL",
        "738",
    ),
    (
        "63",
        "",
        "Charges financières",
        "Financial expenses",
        C,
        "FINANCIAL",
        "63",
    ),
    (
        "631",
        "63",
        "Charges d'intérêts",
        "Interest expense",
        C,
        "FINANCIAL",
        "631",
    ),
    (
        "633",
        "63",
        "Pertes de change",
        "Foreign exchange losses",
        C,
        "FINANCIAL",
        "633",
    ),
    (
        "75",
        "",
        "Produits non courants",
        "Non-recurring income",
        P,
        "NON_RECURRING",
        "75",
    ),
    (
        "751",
        "75",
        "Produits des cessions d'immobilisations",
        "Gains on disposals",
        P,
        "NON_RECURRING",
        "751",
    ),
    (
        "758",
        "75",
        "Autres produits non courants",
        "Other non-recurring income",
        P,
        "NON_RECURRING",
        "758",
    ),
    (
        "65",
        "",
        "Charges non courantes",
        "Non-recurring expenses",
        C,
        "NON_RECURRING",
        "65",
    ),
    (
        "651",
        "65",
        "Valeurs nettes des immobilisations cédées",
        "Net book value of disposals",
        C,
        "NON_RECURRING",
        "651",
    ),
    (
        "658",
        "65",
        "Autres charges non courantes",
        "Other non-recurring expenses",
        C,
        "NON_RECURRING",
        "658",
    ),
    (
        "67",
        "",
        "Impôts sur les résultats",
        "Income tax",
        C,
        "INCOME_TAX",
        "67",
    ),
];
/// Higher education, on the CGNC skeleton (3 levels): sector accounts
/// extend a CGNC code with 10–49, accounts shared with the clinic use 90–99, so it merges with the
/// CGNC and clinic templates without code clashes.
const HIGHER_EDUCATION: &[Row] = &[
    (
        "71",
        "",
        "Produits d'exploitation",
        "Operating income",
        P,
        "REVENUE",
        "71",
    ),
    (
        "712",
        "71",
        "Ventes de biens et services produits",
        "Sales of products and services",
        P,
        "REVENUE",
        "712",
    ),
    (
        "712411",
        "712",
        "Frais de scolarité",
        "Tuition fees",
        P,
        "REVENUE",
        "7124",
    ),
    (
        "712412",
        "712",
        "Frais d'inscription",
        "Registration fees",
        P,
        "REVENUE",
        "7124",
    ),
    (
        "712413",
        "712",
        "Formation continue",
        "Executive education",
        P,
        "REVENUE",
        "7124",
    ),
    (
        "712414",
        "712",
        "Frais de dossier et de concours",
        "Application and admission fees",
        P,
        "REVENUE",
        "7124",
    ),
    (
        "716",
        "71",
        "Subventions d'exploitation",
        "Operating grants",
        P,
        "OTHER_INCOME",
        "716",
    ),
    (
        "71611",
        "716",
        "Subventions et dotations",
        "Grants and endowments",
        P,
        "OTHER_INCOME",
        "716",
    ),
    (
        "718",
        "71",
        "Autres produits d'exploitation",
        "Other operating income",
        P,
        "OTHER_INCOME",
        "718",
    ),
    (
        "71811",
        "718",
        "Recherche et expertise",
        "Research and consulting",
        P,
        "OTHER_INCOME",
        "718",
    ),
    (
        "71812",
        "718",
        "Hébergement et restauration",
        "Housing and catering",
        P,
        "OTHER_INCOME",
        "718",
    ),
    (
        "61",
        "",
        "Charges d'exploitation",
        "Operating expenses",
        C,
        "EXTERNAL",
        "61",
    ),
    (
        "612",
        "61",
        "Achats consommés de matières et fournitures",
        "Materials and supplies consumed",
        C,
        "PURCHASES",
        "612",
    ),
    (
        "61211",
        "612",
        "Fournitures pédagogiques",
        "Teaching supplies",
        C,
        "PURCHASES",
        "6125",
    ),
    (
        "61212",
        "612",
        "Documentation et bibliothèque",
        "Library and documentation",
        C,
        "PURCHASES",
        "6125",
    ),
    (
        "613",
        "61",
        "Autres charges externes",
        "Other external expenses",
        C,
        "EXTERNAL",
        "613",
    ),
    (
        "6131",
        "613",
        "Locations et charges locatives",
        "Rent and service charges",
        C,
        "EXTERNAL",
        "6131",
    ),
    (
        "61311",
        "613",
        "Honoraires vacataires",
        "Visiting lecturer fees",
        C,
        "EXTERNAL",
        "6136",
    ),
    (
        "61312",
        "613",
        "Maintenance et énergie",
        "Maintenance and energy",
        C,
        "EXTERNAL",
        "6133",
    ),
    (
        "61313",
        "613",
        "Communication et recrutement d'étudiants",
        "Marketing and student recruitment",
        C,
        "EXTERNAL",
        "6144",
    ),
    (
        "61391",
        "613",
        "Frais de gestion holding",
        "Holding management fees",
        C,
        "EXTERNAL",
        "6136",
    ),
    (
        "616",
        "61",
        "Impôts et taxes",
        "Taxes and duties",
        C,
        "TAXES",
        "616",
    ),
    (
        "617",
        "61",
        "Charges de personnel",
        "Personnel expenses",
        C,
        "PERSONNEL",
        "617",
    ),
    (
        "61711",
        "617",
        "Rémunérations des enseignants permanents",
        "Permanent faculty salaries",
        C,
        "PERSONNEL",
        "6171",
    ),
    (
        "61791",
        "617",
        "Rémunérations administratives",
        "Administrative salaries",
        C,
        "PERSONNEL",
        "6171",
    ),
    (
        "6174",
        "617",
        "Charges sociales",
        "Social charges",
        C,
        "PERSONNEL",
        "6174",
    ),
    (
        "619",
        "61",
        "Dotations d'exploitation",
        "Depreciation and provisions",
        C,
        "DEPRECIATION",
        "619",
    ),
    (
        "63",
        "",
        "Charges financières",
        "Financial expenses",
        C,
        "FINANCIAL",
        "63",
    ),
    (
        "631",
        "63",
        "Charges d'intérêts",
        "Interest expense",
        C,
        "FINANCIAL",
        "631",
    ),
    (
        "67",
        "",
        "Impôts sur les résultats",
        "Income tax",
        C,
        "INCOME_TAX",
        "67",
    ),
];

/// Clinic, on the CGNC skeleton: sector accounts use children 50–89.
const CLINIC: &[Row] = &[
    (
        "71",
        "",
        "Produits d'exploitation",
        "Operating income",
        P,
        "REVENUE",
        "71",
    ),
    (
        "711",
        "71",
        "Ventes de marchandises",
        "Sales of goods",
        P,
        "REVENUE",
        "711",
    ),
    (
        "71151",
        "711",
        "Pharmacie facturée",
        "Billed pharmacy",
        P,
        "REVENUE",
        "711",
    ),
    (
        "712",
        "71",
        "Ventes de biens et services produits",
        "Sales of products and services",
        P,
        "REVENUE",
        "712",
    ),
    (
        "712451",
        "712",
        "Hospitalisation",
        "Inpatient stays",
        P,
        "REVENUE",
        "7124",
    ),
    (
        "712452",
        "712",
        "Consultations",
        "Consultations",
        P,
        "REVENUE",
        "7124",
    ),
    (
        "712453",
        "712",
        "Actes techniques et imagerie",
        "Procedures and imaging",
        P,
        "REVENUE",
        "7124",
    ),
    ("712454", "712", "Laboratoire", "Laboratory", P, "REVENUE", "7124"),
    ("712455", "712", "Urgences", "Emergency", P, "REVENUE", "7124"),
    (
        "718",
        "71",
        "Autres produits d'exploitation",
        "Other operating income",
        P,
        "OTHER_INCOME",
        "718",
    ),
    (
        "61",
        "",
        "Charges d'exploitation",
        "Operating expenses",
        C,
        "EXTERNAL",
        "61",
    ),
    (
        "612",
        "61",
        "Achats consommés de matières et fournitures",
        "Materials and supplies consumed",
        C,
        "PURCHASES",
        "612",
    ),
    ("61251", "612", "Médicaments", "Drugs", C, "PURCHASES", "6121"),
    (
        "61252",
        "612",
        "Consommables médicaux",
        "Medical supplies",
        C,
        "PURCHASES",
        "6121",
    ),
    (
        "61253",
        "612",
        "Restauration des patients",
        "Patient catering",
        C,
        "PURCHASES",
        "6125",
    ),
    (
        "613",
        "61",
        "Autres charges externes",
        "Other external expenses",
        C,
        "EXTERNAL",
        "613",
    ),
    (
        "6131",
        "613",
        "Locations et charges locatives",
        "Rent and service charges",
        C,
        "EXTERNAL",
        "6131",
    ),
    (
        "61351",
        "613",
        "Honoraires médicaux",
        "Physician fees",
        C,
        "EXTERNAL",
        "6136",
    ),
    (
        "61352",
        "613",
        "Sous-traitance médicale",
        "Medical subcontracting",
        C,
        "EXTERNAL",
        "6132",
    ),
    (
        "61353",
        "613",
        "Maintenance biomédicale",
        "Biomedical maintenance",
        C,
        "EXTERNAL",
        "6133",
    ),
    (
        "61391",
        "613",
        "Frais de gestion holding",
        "Holding management fees",
        C,
        "EXTERNAL",
        "6136",
    ),
    (
        "616",
        "61",
        "Impôts et taxes",
        "Taxes and duties",
        C,
        "TAXES",
        "616",
    ),
    (
        "617",
        "61",
        "Charges de personnel",
        "Personnel expenses",
        C,
        "PERSONNEL",
        "617",
    ),
    (
        "61751",
        "617",
        "Rémunérations des soignants",
        "Nursing staff salaries",
        C,
        "PERSONNEL",
        "6171",
    ),
    (
        "61791",
        "617",
        "Rémunérations administratives",
        "Administrative salaries",
        C,
        "PERSONNEL",
        "6171",
    ),
    (
        "6174",
        "617",
        "Charges sociales",
        "Social charges",
        C,
        "PERSONNEL",
        "6174",
    ),
    (
        "619",
        "61",
        "Dotations d'exploitation",
        "Depreciation and provisions",
        C,
        "DEPRECIATION",
        "619",
    ),
    (
        "63",
        "",
        "Charges financières",
        "Financial expenses",
        C,
        "FINANCIAL",
        "63",
    ),
    (
        "631",
        "63",
        "Charges d'intérêts",
        "Interest expense",
        C,
        "FINANCIAL",
        "631",
    ),
    (
        "67",
        "",
        "Impôts sur les résultats",
        "Income tax",
        C,
        "INCOME_TAX",
        "67",
    ),
];

const GENERIC: &[Row] = &[
    ("REV", "", "Chiffre d'affaires", "Revenue", P, "REVENUE", ""),
    (
        "REV-GOODS",
        "REV",
        "Ventes de biens",
        "Sales of goods",
        P,
        "REVENUE",
        "",
    ),
    (
        "REV-SERV",
        "REV",
        "Prestations de services",
        "Services",
        P,
        "REVENUE",
        "",
    ),
    (
        "OTH-INC",
        "",
        "Autres produits",
        "Other income",
        P,
        "OTHER_INCOME",
        "",
    ),
    ("COGS", "", "Coût des ventes", "Cost of sales", C, "PURCHASES", ""),
    (
        "OPEX",
        "",
        "Charges externes",
        "Operating expenses",
        C,
        "EXTERNAL",
        "",
    ),
    ("OPEX-RENT", "OPEX", "Loyers", "Rent", C, "EXTERNAL", ""),
    (
        "OPEX-FEES",
        "OPEX",
        "Honoraires",
        "Professional fees",
        C,
        "EXTERNAL",
        "",
    ),
    ("OPEX-IT", "OPEX", "Informatique", "IT", C, "EXTERNAL", ""),
    ("OPEX-MKT", "OPEX", "Marketing", "Marketing", C, "EXTERNAL", ""),
    ("OPEX-TRAVEL", "OPEX", "Déplacements", "Travel", C, "EXTERNAL", ""),
    ("TAX", "", "Impôts et taxes", "Taxes and duties", C, "TAXES", ""),
    (
        "PERS",
        "",
        "Charges de personnel",
        "Personnel expenses",
        C,
        "PERSONNEL",
        "",
    ),
    ("PERS-SAL", "PERS", "Salaires", "Salaries", C, "PERSONNEL", ""),
    (
        "PERS-SOC",
        "PERS",
        "Charges sociales",
        "Social charges",
        C,
        "PERSONNEL",
        "",
    ),
    (
        "DA",
        "",
        "Dotations aux amortissements",
        "Depreciation and amortisation",
        C,
        "DEPRECIATION",
        "",
    ),
    (
        "OTH-EXP",
        "",
        "Autres charges",
        "Other expenses",
        C,
        "OTHER_EXPENSES",
        "",
    ),
    (
        "FIN-INC",
        "",
        "Produits financiers",
        "Financial income",
        P,
        "FINANCIAL",
        "",
    ),
    (
        "FIN-EXP",
        "",
        "Charges financières",
        "Financial expenses",
        C,
        "FINANCIAL",
        "",
    ),
    (
        "NR-INC",
        "",
        "Produits non courants",
        "Non-recurring income",
        P,
        "NON_RECURRING",
        "",
    ),
    (
        "NR-EXP",
        "",
        "Charges non courantes",
        "Non-recurring expenses",
        C,
        "NON_RECURRING",
        "",
    ),
    (
        "CIT",
        "",
        "Impôt sur les résultats",
        "Income tax",
        C,
        "INCOME_TAX",
        "",
    ),
];

fn rows(template: ChartTemplate) -> &'static [Row] {
    match template {
        ChartTemplate::CgncSimplified => CGNC,
        ChartTemplate::HigherEducation => HIGHER_EDUCATION,
        ChartTemplate::Clinic => CLINIC,
        ChartTemplate::GenericInternational => GENERIC,
    }
}

/// Accounts of a template, parents first, with levels and display order.
pub fn chart(template: ChartTemplate) -> Vec<Account> {
    let list = rows(template);
    let level = |mut code: &str| {
        let mut depth = 1u8;
        while let Some(parent) = list
            .iter()
            .find(|r| r.0 == code)
            .map(|r| r.1)
            .filter(|p| !p.is_empty())
        {
            depth += 1;
            code = parent;
        }
        depth
    };
    list.iter()
        .enumerate()
        .map(|(i, &(code, parent, fr, en, nature, family, cgnc))| Account {
            code: code.into(),
            parent: (!parent.is_empty()).then(|| parent.into()),
            level: level(code),
            label_fr: fr.into(),
            label_en: en.into(),
            nature: nature.into(),
            family: family.into(),
            cgnc_ref: (!cgnc.is_empty()).then(|| cgnc.into()),
            driver: None,
            sort: i32::try_from(i + 1).unwrap_or(i32::MAX) * 10,
        })
        .collect()
}

/// (code, label fr, label en, unit, aggregation, sector).
type DriverRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

const DRIVERS: &[DriverRow] = &[
    (
        "STUDENTS",
        "Effectif étudiants",
        "Student headcount",
        "étudiants",
        "LAST",
        "HIGHER_EDUCATION",
    ),
    (
        "NEW_ENROLLED",
        "Nouveaux inscrits",
        "New enrolments",
        "étudiants",
        "SUM",
        "HIGHER_EDUCATION",
    ),
    (
        "GRADUATES",
        "Diplômés",
        "Graduates",
        "diplômés",
        "SUM",
        "HIGHER_EDUCATION",
    ),
    (
        "TEACHING_HOURS",
        "Heures d'enseignement",
        "Teaching hours",
        "h",
        "SUM",
        "HIGHER_EDUCATION",
    ),
    ("BEDS", "Lits", "Beds", "lits", "LAST", "HEALTH"),
    (
        "PATIENT_DAYS",
        "Journées d'hospitalisation",
        "Patient days",
        "journées",
        "SUM",
        "HEALTH",
    ),
    (
        "ADMISSIONS",
        "Admissions",
        "Admissions",
        "admissions",
        "SUM",
        "HEALTH",
    ),
    (
        "CONSULTATIONS",
        "Consultations",
        "Consultations",
        "consultations",
        "SUM",
        "HEALTH",
    ),
    ("PROCEDURES", "Actes", "Procedures", "actes", "SUM", "HEALTH"),
    (
        "ER_VISITS",
        "Passages aux urgences",
        "Emergency visits",
        "passages",
        "SUM",
        "HEALTH",
    ),
    ("FTE", "ETP", "FTE", "ETP", "AVG", ""),
    ("AREA", "Surface", "Floor area", "m²", "LAST", ""),
];

/// Driver units for a sector (`None`: the whole catalog). Common units
/// (ETP, m²) are always included.
pub fn drivers(sector: Option<&str>) -> Vec<DriverUnit> {
    DRIVERS
        .iter()
        .filter(|r| sector.is_none_or(|s| r.5.is_empty() || r.5 == s))
        .map(|&(code, fr, en, unit, agg, sector)| DriverUnit {
            code: code.into(),
            label_fr: fr.into(),
            label_en: en.into(),
            unit: unit.into(),
            agg_mode: agg.into(),
            sector: (!sector.is_empty()).then(|| sector.into()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{Context, ProjectSettings, SettingRecord};
    use super::*;

    #[test]
    fn every_template_is_a_valid_chart() {
        for template in ChartTemplate::ALL {
            let mut settings = ProjectSettings::default();
            for account in chart(template) {
                let ctx = Context {
                    entities: &[],
                    bus: &[],
                    settings: &settings,
                };
                let record = SettingRecord::Account(account);
                assert_eq!(ctx.validate(&record), Ok(()), "{template:?} {:?}", record.key());
                settings.put(record);
            }
            assert!(settings.accounts.len() >= 20, "{template:?}");
        }
    }

    /// Templates are combined into one group chart (a mixed group ticks
    /// several): a code found in two templates must mean the same account,
    /// otherwise the second template would silently lose it.
    #[test]
    fn shared_codes_mean_the_same_account_in_every_template() {
        let key = |a: &Account| {
            (
                a.parent.clone(),
                a.level,
                a.label_fr.clone(),
                a.label_en.clone(),
                a.nature.clone(),
                a.family.clone(),
                a.cgnc_ref.clone(),
            )
        };
        for (i, x) in ChartTemplate::ALL.iter().enumerate() {
            for y in &ChartTemplate::ALL[i + 1..] {
                let other = chart(*y);
                for a in chart(*x) {
                    if let Some(b) = other.iter().find(|b| b.code == a.code) {
                        assert_eq!(key(&a), key(b), "{x:?} / {y:?}: code {}", a.code);
                    }
                }
            }
        }
    }

    #[test]
    fn driver_templates_follow_the_sector() {
        let health = drivers(Some("HEALTH"));
        assert!(health.iter().any(|d| d.code == "PATIENT_DAYS"));
        assert!(health.iter().any(|d| d.code == "FTE"));
        assert!(!health.iter().any(|d| d.code == "STUDENTS"));
        assert_eq!(drivers(None).len(), DRIVERS.len());
    }
}
