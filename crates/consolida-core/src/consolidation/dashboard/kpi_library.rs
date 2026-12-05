//! Built-in KPI library (PRD EX-K01, EX-K02), validated by the owner on
//! 05/12/2026 (docs/KPI_LIBRARY.md): one card per indicator, its formula
//! in the KPI language (`consolidation::formula`), its unit and the
//! direction that is favourable. Labels, reading and methodological source
//! of each code are in the i18n files (`kpiLibrary.<CODE>`).

use serde::{Deserialize, Serialize};

/// Section of the transversal indicators (every sector).
pub const ALL_SECTORS: &str = "ALL";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum SectorKpiUnit {
    /// Basis points.
    Percent,
    /// Cents.
    Money,
    /// Cents per unit (`per`: student, bed…).
    MoneyPerUnit,
    /// Hundredths of a unit (`per`: days, hours, months, count, ratio).
    Quantity,
}

/// Which way the indicator should go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum KpiDirection {
    Up,
    Down,
    /// Close to a target: no variance is favourable or unfavourable.
    Target,
}

/// A card of the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LibraryKpi {
    pub code: &'static str,
    pub sector: &'static str,
    pub unit: SectorKpiUnit,
    /// Unit of a per-unit amount or of a quantity (i18n `kpiPer.<CODE>`).
    pub per: Option<&'static str>,
    pub direction: KpiDirection,
    pub formula: &'static str,
}

/// Units of a per-unit amount (`MONEY_PER_UNIT`).
pub const PER_UNIT_CODES: [&str; 11] = [
    "FTE",
    "ACT",
    "HOUR",
    "DAY",
    "PATIENT_DAY",
    "BED",
    "STORE",
    "SQM",
    "TICKET",
    "UNIT",
    "STUDENT",
];
/// Units of a quantity (`QUANTITY`).
pub const QUANTITY_CODES: [&str; 5] = ["HOURS", "DAYS", "MONTHS", "COUNT", "RATIO"];

/// A default group of accounts (`GRP`), set for the chart templates;
/// members are account codes, prefixes (`61*`) or families (`FAM:…`).
pub struct DefaultGroup {
    pub code: &'static str,
    pub label_fr: &'static str,
    pub label_en: &'static str,
    pub members: &'static [&'static str],
}

pub const DEFAULT_GROUPS: [DefaultGroup; 11] = [
    DefaultGroup {
        code: "TUITION",
        label_fr: "Frais de scolarité",
        label_en: "Tuition fees",
        members: &["712411"],
    },
    DefaultGroup {
        code: "PEDAGOGICAL_COST",
        label_fr: "Coût pédagogique",
        label_en: "Teaching cost",
        members: &["61711", "61311"],
    },
    DefaultGroup {
        code: "VACATIONS",
        label_fr: "Vacations",
        label_en: "Visiting lecturers",
        members: &["61311"],
    },
    DefaultGroup {
        code: "MEDICAL_CONSUMABLES",
        label_fr: "Consommables médicaux",
        label_en: "Medical consumables",
        members: &["61251", "61252"],
    },
    DefaultGroup {
        code: "NURSING_PAYROLL",
        label_fr: "Masse salariale soignante",
        label_en: "Nursing payroll",
        members: &["61751"],
    },
    DefaultGroup {
        code: "CARE_REVENUE",
        label_fr: "Produits des soins",
        label_en: "Care revenue",
        members: &["712452", "712453"],
    },
    DefaultGroup {
        code: "VARIABLE_COSTS",
        label_fr: "Charges variables",
        label_en: "Variable costs",
        members: &["FAM:PURCHASES"],
    },
    DefaultGroup {
        code: "SUBCONTRACTING",
        label_fr: "Sous-traitance",
        label_en: "Subcontracting",
        members: &[],
    },
    DefaultGroup {
        code: "ENERGY",
        label_fr: "Énergie",
        label_en: "Energy",
        members: &[],
    },
    DefaultGroup {
        code: "MAINTENANCE",
        label_fr: "Entretien et maintenance",
        label_en: "Maintenance",
        members: &[],
    },
    DefaultGroup {
        code: "NON_RECOVERABLE",
        label_fr: "Charges non récupérables",
        label_en: "Non-recoverable charges",
        members: &[],
    },
];

pub const LIBRARY: [LibraryKpi; 69] = [
    LibraryKpi {
        code: "REVENUE_GROWTH",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE") - PREV(FAM("REVENUE")), PREV(FAM("REVENUE")))"#,
    },
    LibraryKpi {
        code: "GROSS_MARGIN_RATE",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("GROSS_MARGIN"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "VALUE_ADDED_RATE",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("VALUE_ADDED"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "EBITDA",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Money,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"RUB("EBITDA")"#,
    },
    LibraryKpi {
        code: "EBITDA_MARGIN",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("EBITDA"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "OPERATING_RESULT",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Money,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"RUB("OPERATING_RESULT")"#,
    },
    LibraryKpi {
        code: "OPERATING_MARGIN",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("OPERATING_RESULT"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "NET_MARGIN",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("NET_RESULT"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "PAYROLL_RATIO",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(FAM("PERSONNEL"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "EXTERNAL_RATIO",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(FAM("EXTERNAL"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "OVERHEAD_RATIO",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(RUB("SUPPORT_CHARGES"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "COST_COVERAGE",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("INCOME"), RUB("CHARGES"))"#,
    },
    LibraryKpi {
        code: "BREAK_EVEN",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Money,
        per: None,
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(RUB("CHARGES") - GRP("VARIABLE_COSTS"), 1 - SAFE_DIV(GRP("VARIABLE_COSTS"), FAM("REVENUE")))"#,
    },
    LibraryKpi {
        code: "BUDGET_VARIANCE",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Money,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"RUB("NET_RESULT") - REF(RUB("NET_RESULT"))"#,
    },
    LibraryKpi {
        code: "REVENUE_VARIANCE",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE") - REF(FAM("REVENUE")), REF(FAM("REVENUE")))"#,
    },
    LibraryKpi {
        code: "BUDGET_EXECUTION",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Target,
        formula: r#"SAFE_DIV(RUB("CHARGES"), REF(RUB("CHARGES")))"#,
    },
    LibraryKpi {
        code: "FORECAST_ACCURACY",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"1 - SAFE_DIV(ABS(RUB("NET_RESULT") - REF(RUB("NET_RESULT"))), ABS(REF(RUB("NET_RESULT"))))"#,
    },
    LibraryKpi {
        code: "DSO",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::Quantity,
        per: Some("DAYS"),
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(DRV("RECEIVABLES"), FAM("REVENUE")) * DAYS()"#,
    },
    LibraryKpi {
        code: "REVENUE_PER_FTE",
        sector: ALL_SECTORS,
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("FTE"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE"), DRV("FTE"))"#,
    },
    LibraryKpi {
        code: "REVENUE_PER_STUDENT",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("STUDENT"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE"), DRV("STUDENTS"))"#,
    },
    LibraryKpi {
        code: "COST_PER_STUDENT",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("STUDENT"),
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(RUB("CHARGES"), DRV("STUDENTS"))"#,
    },
    LibraryKpi {
        code: "PEDAGOGICAL_COST_PER_STUDENT",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("STUDENT"),
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(GRP("PEDAGOGICAL_COST"), DRV("STUDENTS"))"#,
    },
    LibraryKpi {
        code: "COST_PER_TEACHING_HOUR",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("HOUR"),
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(GRP("PEDAGOGICAL_COST"), DRV("TEACHING_HOURS"))"#,
    },
    LibraryKpi {
        code: "HOURS_PER_STUDENT",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Quantity,
        per: Some("HOURS"),
        direction: KpiDirection::Target,
        formula: r#"SAFE_DIV(DRV("TEACHING_HOURS"), DRV("STUDENTS"))"#,
    },
    LibraryKpi {
        code: "STUDENTS_PER_TEACHER",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Quantity,
        per: Some("RATIO"),
        direction: KpiDirection::Target,
        formula: r#"SAFE_DIV(DRV("STUDENTS"), DRV("TEACHER_FTE"))"#,
    },
    LibraryKpi {
        code: "PERMANENT_HOURS_SHARE",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("PERMANENT_HOURS"), DRV("TEACHING_HOURS"))"#,
    },
    LibraryKpi {
        code: "VACATION_COST_SHARE",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Target,
        formula: r#"SAFE_DIV(GRP("VACATIONS"), GRP("PEDAGOGICAL_COST"))"#,
    },
    LibraryKpi {
        code: "FILL_RATE",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("STUDENTS"), DRV("CAPACITY"))"#,
    },
    LibraryKpi {
        code: "NEW_ENROLMENT_SHARE",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Target,
        formula: r#"SAFE_DIV(DRV("NEW_ENROLLED"), DRV("STUDENTS"))"#,
    },
    LibraryKpi {
        code: "RETENTION_RATE",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("RE_ENROLLED"), DRV("RE_ENROLLABLE"))"#,
    },
    LibraryKpi {
        code: "SUCCESS_RATE",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("GRADUATES"), DRV("EXAM_CANDIDATES"))"#,
    },
    LibraryKpi {
        code: "PROGRAM_MARGIN",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("EBITDA"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "TUITION_COLLECTION_RATE",
        sector: "HIGHER_EDUCATION",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("FEES_COLLECTED"), GRP("TUITION"))"#,
    },
    LibraryKpi {
        code: "BED_OCCUPANCY",
        sector: "HEALTH",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("PATIENT_DAYS"), DRV("BEDS") * DAYS())"#,
    },
    LibraryKpi {
        code: "AVERAGE_LENGTH_OF_STAY",
        sector: "HEALTH",
        unit: SectorKpiUnit::Quantity,
        per: Some("DAYS"),
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(DRV("PATIENT_DAYS"), DRV("ADMISSIONS"))"#,
    },
    LibraryKpi {
        code: "BED_TURNOVER",
        sector: "HEALTH",
        unit: SectorKpiUnit::Quantity,
        per: Some("RATIO"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("ADMISSIONS"), DRV("BEDS"))"#,
    },
    LibraryKpi {
        code: "REVENUE_PER_BED",
        sector: "HEALTH",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("BED"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE"), DRV("BEDS"))"#,
    },
    LibraryKpi {
        code: "REVENUE_PER_PATIENT_DAY",
        sector: "HEALTH",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("PATIENT_DAY"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE"), DRV("PATIENT_DAYS"))"#,
    },
    LibraryKpi {
        code: "COST_PER_PATIENT_DAY",
        sector: "HEALTH",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("PATIENT_DAY"),
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(RUB("CHARGES"), DRV("PATIENT_DAYS"))"#,
    },
    LibraryKpi {
        code: "REVENUE_PER_CARE_ACT",
        sector: "HEALTH",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("ACT"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(GRP("CARE_REVENUE"), DRV("CONSULTATIONS") + DRV("PROCEDURES"))"#,
    },
    LibraryKpi {
        code: "CONSUMABLES_RATIO",
        sector: "HEALTH",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(GRP("MEDICAL_CONSUMABLES"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "NURSING_PAYROLL_RATIO",
        sector: "HEALTH",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(GRP("NURSING_PAYROLL"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "FTE_PER_BED",
        sector: "HEALTH",
        unit: SectorKpiUnit::Quantity,
        per: Some("RATIO"),
        direction: KpiDirection::Target,
        formula: r#"SAFE_DIV(DRV("FTE"), DRV("BEDS"))"#,
    },
    LibraryKpi {
        code: "ER_VISITS_PER_DAY",
        sector: "HEALTH",
        unit: SectorKpiUnit::Quantity,
        per: Some("COUNT"),
        direction: KpiDirection::Target,
        formula: r#"SAFE_DIV(DRV("ER_VISITS"), DAYS())"#,
    },
    LibraryKpi {
        code: "THIRD_PARTY_SHARE",
        sector: "HEALTH",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Target,
        formula: r#"SAFE_DIV(DRV("THIRD_PARTY_REVENUE"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "UTILIZATION_RATE",
        sector: "SERVICES",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("BILLABLE_HOURS"), DRV("AVAILABLE_HOURS"))"#,
    },
    LibraryKpi {
        code: "AVERAGE_DAILY_RATE",
        sector: "SERVICES",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("DAY"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE"), DRV("BILLED_DAYS"))"#,
    },
    LibraryKpi {
        code: "PAYROLL_PER_BILLABLE_HOUR",
        sector: "SERVICES",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("HOUR"),
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(FAM("PERSONNEL"), DRV("BILLABLE_HOURS"))"#,
    },
    LibraryKpi {
        code: "SUBCONTRACTING_RATIO",
        sector: "SERVICES",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Target,
        formula: r#"SAFE_DIV(GRP("SUBCONTRACTING"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "BACKLOG_COVER",
        sector: "SERVICES",
        unit: SectorKpiUnit::Quantity,
        per: Some("MONTHS"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("BACKLOG"), SAFE_DIV(FAM("REVENUE"), MONTHS()))"#,
    },
    LibraryKpi {
        code: "VALUE_ADDED_PER_FTE",
        sector: "SERVICES",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("FTE"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("VALUE_ADDED"), DRV("FTE"))"#,
    },
    LibraryKpi {
        code: "COMMERCIAL_MARGIN_RATE",
        sector: "TRADE",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("GROSS_MARGIN"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "REVENUE_PER_SQM",
        sector: "TRADE",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("SQM"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE"), DRV("AREA"))"#,
    },
    LibraryKpi {
        code: "AVERAGE_BASKET",
        sector: "TRADE",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("TICKET"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE"), DRV("TICKETS"))"#,
    },
    LibraryKpi {
        code: "REVENUE_PER_STORE",
        sector: "TRADE",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("STORE"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE"), DRV("STORES"))"#,
    },
    LibraryKpi {
        code: "STOCK_TURNOVER",
        sector: "TRADE",
        unit: SectorKpiUnit::Quantity,
        per: Some("RATIO"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("PURCHASES"), DRV("INVENTORY"))"#,
    },
    LibraryKpi {
        code: "DAYS_OF_INVENTORY",
        sector: "TRADE",
        unit: SectorKpiUnit::Quantity,
        per: Some("DAYS"),
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(DRV("INVENTORY"), FAM("PURCHASES")) * DAYS()"#,
    },
    LibraryKpi {
        code: "MATERIAL_COST_RATIO",
        sector: "INDUSTRY",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(FAM("PURCHASES"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "UNIT_COST",
        sector: "INDUSTRY",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("UNIT"),
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(RUB("CHARGES"), DRV("UNITS_PRODUCED"))"#,
    },
    LibraryKpi {
        code: "CAPACITY_UTILIZATION",
        sector: "INDUSTRY",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("UNITS_PRODUCED"), DRV("CAPACITY_UNITS"))"#,
    },
    LibraryKpi {
        code: "SCRAP_RATE",
        sector: "INDUSTRY",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(DRV("SCRAP_UNITS"), DRV("UNITS_PRODUCED"))"#,
    },
    LibraryKpi {
        code: "ENERGY_RATIO",
        sector: "INDUSTRY",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(GRP("ENERGY"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "VALUE_ADDED_PER_FTE_IND",
        sector: "INDUSTRY",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("FTE"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("VALUE_ADDED"), DRV("FTE"))"#,
    },
    LibraryKpi {
        code: "FINANCIAL_OCCUPANCY",
        sector: "REAL_ESTATE",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE"), DRV("POTENTIAL_RENT"))"#,
    },
    LibraryKpi {
        code: "PHYSICAL_OCCUPANCY",
        sector: "REAL_ESTATE",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(DRV("LET_AREA"), DRV("AREA"))"#,
    },
    LibraryKpi {
        code: "RENT_PER_SQM",
        sector: "REAL_ESTATE",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("SQM"),
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(FAM("REVENUE"), DRV("LET_AREA"))"#,
    },
    LibraryKpi {
        code: "NON_RECOVERABLE_RATIO",
        sector: "REAL_ESTATE",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Down,
        formula: r#"SAFE_DIV(GRP("NON_RECOVERABLE"), FAM("REVENUE"))"#,
    },
    LibraryKpi {
        code: "MAINTENANCE_PER_SQM",
        sector: "REAL_ESTATE",
        unit: SectorKpiUnit::MoneyPerUnit,
        per: Some("SQM"),
        direction: KpiDirection::Target,
        formula: r#"SAFE_DIV(GRP("MAINTENANCE"), DRV("AREA"))"#,
    },
    LibraryKpi {
        code: "NOI_MARGIN",
        sector: "REAL_ESTATE",
        unit: SectorKpiUnit::Percent,
        per: None,
        direction: KpiDirection::Up,
        formula: r#"SAFE_DIV(RUB("EBITDA"), FAM("REVENUE"))"#,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consolidation::formula::{check, parse, Known};
    use crate::project::settings::FAMILIES;

    #[test]
    fn every_card_has_a_valid_formula_and_a_unique_code() {
        let groups: Vec<&str> = DEFAULT_GROUPS.iter().map(|g| g.code).collect();
        let known = Known {
            families: &FAMILIES,
            accounts: vec![],
            groups,
            drivers: None,
        };
        let mut codes = std::collections::BTreeSet::new();
        for k in LIBRARY {
            let e = parse(k.formula).unwrap_or_else(|e| panic!("{}: {e:?}", k.code));
            assert_eq!(check(&e, &known), Ok(()), "{}", k.code);
            assert!(codes.insert(k.code), "{} twice", k.code);
            assert_eq!(
                k.per.is_some(),
                matches!(k.unit, SectorKpiUnit::MoneyPerUnit | SectorKpiUnit::Quantity),
                "{}",
                k.code
            );
        }
    }

    #[test]
    fn the_library_has_the_minimum_content_of_the_prd() {
        let count = |s: &str| LIBRARY.iter().filter(|k| k.sector == s).count();
        assert!(count(ALL_SECTORS) >= 15);
        assert!(count("HIGHER_EDUCATION") >= 12);
        assert!(count("HEALTH") >= 10);
        for s in ["SERVICES", "TRADE", "INDUSTRY", "REAL_ESTATE"] {
            assert!(count(s) >= 6, "{s}");
        }
    }
}
