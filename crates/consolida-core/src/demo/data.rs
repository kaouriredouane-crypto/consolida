//! Fictitious holding « Groupe Atlas Éducation & Santé » (ARCHITECTURE §11).
//! All names are invented. Annual budgets are in whole MAD.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Sector {
    HigherEducation,
    Health,
    Holding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum BudgetType {
    Charges,
    Produits,
    Mixte,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum BuRole {
    Productive,
    Support,
}

/// Management family of an account (SIG presentation, PRD EX-P10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Family {
    Revenue,
    OtherIncome,
    Purchases,
    External,
    Taxes,
    Personnel,
    Depreciation,
    Financial,
    IncomeTax,
}

impl Family {
    pub const ALL: [Family; 9] = [
        Family::Revenue,
        Family::OtherIncome,
        Family::Purchases,
        Family::External,
        Family::Taxes,
        Family::Personnel,
        Family::Depreciation,
        Family::Financial,
        Family::IncomeTax,
    ];

    pub const fn is_income(self) -> bool {
        matches!(self, Family::Revenue | Family::OtherIncome)
    }
}

pub struct EntityDef {
    pub code: &'static str,
    pub name: &'static str,
    /// Short name used in generated messages (90 characters at most).
    pub short_name: &'static str,
    pub sector: Sector,
    pub fy_start_month: u8,
    pub ownership_bps: i64,
    pub city: &'static str,
}

pub struct BuDef {
    pub code: &'static str,
    pub name: &'static str,
    pub entity: &'static str,
    pub budget_type: BudgetType,
    pub role: BuRole,
    /// Value of the "Activité groupe" transverse axis.
    pub activity: &'static str,
    pub owner: &'static str,
}

pub struct AccountDef {
    pub code: &'static str,
    pub family: Family,
}

pub const HOLDING_NAME: &str = "Groupe Atlas Éducation & Santé";

pub const ENTITIES: [EntityDef; 4] = [
    EntityDef {
        code: "UA",
        name: "Université Atlas des Sciences de la Santé",
        short_name: "Université Atlas Santé",
        sector: Sector::HigherEducation,
        fy_start_month: 9,
        ownership_bps: 10_000,
        city: "Casablanca",
    },
    EntityDef {
        code: "UB",
        name: "École Atlas d'Architecture et de Commerce",
        short_name: "École Atlas",
        sector: Sector::HigherEducation,
        fy_start_month: 9,
        ownership_bps: 8_500,
        city: "Rabat",
    },
    EntityDef {
        code: "CC",
        name: "Clinique Atlas Anfa",
        short_name: "Clinique Anfa",
        sector: Sector::Health,
        fy_start_month: 1,
        ownership_bps: 10_000,
        city: "Casablanca",
    },
    EntityDef {
        code: "HO",
        name: "Atlas Holding",
        short_name: "Atlas Holding",
        sector: Sector::Holding,
        fy_start_month: 1,
        ownership_bps: 10_000,
        city: "Casablanca",
    },
];

pub const BUS: [BuDef; 9] = [
    BuDef {
        code: "MED",
        name: "Médecine",
        entity: "UA",
        budget_type: BudgetType::Mixte,
        role: BuRole::Productive,
        activity: "HEALTH_TRAINING",
        owner: "Doyen Médecine",
    },
    BuDef {
        code: "PHA",
        name: "Pharmacie",
        entity: "UA",
        budget_type: BudgetType::Mixte,
        role: BuRole::Productive,
        activity: "HEALTH_TRAINING",
        owner: "Doyen Pharmacie",
    },
    BuDef {
        code: "ING",
        name: "Ingénierie biomédicale",
        entity: "UA",
        budget_type: BudgetType::Mixte,
        role: BuRole::Productive,
        activity: "ENGINEERING_BUSINESS",
        owner: "Directeur Ingénierie",
    },
    BuDef {
        code: "SC",
        name: "Services centraux",
        entity: "UA",
        budget_type: BudgetType::Charges,
        role: BuRole::Support,
        activity: "SUPPORT",
        owner: "Secrétaire général",
    },
    BuDef {
        code: "ARC",
        name: "Architecture",
        entity: "UB",
        budget_type: BudgetType::Mixte,
        role: BuRole::Productive,
        activity: "ENGINEERING_BUSINESS",
        owner: "Directrice Architecture",
    },
    BuDef {
        code: "COM",
        name: "Commerce",
        entity: "UB",
        budget_type: BudgetType::Produits,
        role: BuRole::Productive,
        activity: "ENGINEERING_BUSINESS",
        owner: "Directeur Commerce",
    },
    BuDef {
        code: "HOS",
        name: "Hospitalisation",
        entity: "CC",
        budget_type: BudgetType::Mixte,
        role: BuRole::Productive,
        activity: "CARE",
        owner: "Directeur médical",
    },
    BuDef {
        code: "CON",
        name: "Consultations",
        entity: "CC",
        budget_type: BudgetType::Mixte,
        role: BuRole::Productive,
        activity: "CARE",
        owner: "Responsable consultations",
    },
    BuDef {
        code: "SIE",
        name: "Siège",
        entity: "HO",
        budget_type: BudgetType::Mixte,
        role: BuRole::Support,
        activity: "SUPPORT",
        owner: "Directeur financier groupe",
    },
];

pub const ACCOUNTS: [AccountDef; 20] = [
    AccountDef {
        code: "7111",
        family: Family::Revenue,
    },
    AccountDef {
        code: "7112",
        family: Family::Revenue,
    },
    AccountDef {
        code: "7121",
        family: Family::Revenue,
    },
    AccountDef {
        code: "7122",
        family: Family::Revenue,
    },
    AccountDef {
        code: "7127",
        family: Family::Revenue,
    },
    AccountDef {
        code: "7180",
        family: Family::OtherIncome,
    },
    AccountDef {
        code: "6121",
        family: Family::Purchases,
    },
    AccountDef {
        code: "6125",
        family: Family::Purchases,
    },
    AccountDef {
        code: "6131",
        family: Family::External,
    },
    AccountDef {
        code: "6136",
        family: Family::External,
    },
    AccountDef {
        code: "6137",
        family: Family::External,
    },
    AccountDef {
        code: "6142",
        family: Family::External,
    },
    AccountDef {
        code: "6161",
        family: Family::Taxes,
    },
    AccountDef {
        code: "6171",
        family: Family::Personnel,
    },
    AccountDef {
        code: "6172",
        family: Family::Personnel,
    },
    AccountDef {
        code: "6174",
        family: Family::Personnel,
    },
    AccountDef {
        code: "6176",
        family: Family::Personnel,
    },
    AccountDef {
        code: "6193",
        family: Family::Depreciation,
    },
    AccountDef {
        code: "6311",
        family: Family::Financial,
    },
    AccountDef {
        code: "6701",
        family: Family::IncomeTax,
    },
];

/// Intragroup revenue account and matching charge account.
pub const IC_REVENUE_ACCOUNT: &str = "7127";
pub const IC_CHARGE_ACCOUNT: &str = "6137";

/// One annual budget line: (BU, account, amount in MAD, partner entity).
pub struct BudgetLine {
    pub bu: &'static str,
    pub account: &'static str,
    pub annual_mad: i64,
    pub partner: Option<&'static str>,
    /// Deliberate deviation of actuals vs budget, in basis points.
    pub story_bps: i64,
}

const fn line(bu: &'static str, account: &'static str, annual_mad: i64, story_bps: i64) -> BudgetLine {
    BudgetLine {
        bu,
        account,
        annual_mad,
        partner: None,
        story_bps,
    }
}

const fn ic(bu: &'static str, account: &'static str, annual_mad: i64, partner: &'static str) -> BudgetLine {
    BudgetLine {
        bu,
        account,
        annual_mad,
        partner: Some(partner),
        story_bps: 0,
    }
}

/// Budget of fiscal year 2026-2027. Positive amounts; the sign comes from
/// the account nature.
pub const BUDGET_LINES: &[BudgetLine] = &[
    // Université A — Médecine: tuition above budget (+120 students).
    line("MED", "7111", 98_000_000, 450),
    line("MED", "7112", 4_200_000, 300),
    line("MED", "6125", 1_800_000, 120),
    line("MED", "6131", 6_500_000, 0),
    line("MED", "6136", 9_800_000, 380),
    line("MED", "6142", 3_100_000, 150),
    line("MED", "6161", 900_000, 0),
    line("MED", "6171", 31_000_000, 210),
    line("MED", "6176", 6_200_000, 210),
    line("MED", "6193", 7_400_000, 0),
    // Pharmacie
    line("PHA", "7111", 52_000_000, -150),
    line("PHA", "7112", 2_100_000, -100),
    line("PHA", "6125", 1_200_000, 0),
    line("PHA", "6131", 3_800_000, 0),
    line("PHA", "6136", 5_400_000, -200),
    line("PHA", "6142", 1_900_000, 0),
    line("PHA", "6161", 500_000, 0),
    line("PHA", "6171", 17_500_000, -80),
    line("PHA", "6176", 3_500_000, -80),
    line("PHA", "6193", 4_100_000, 0),
    // Ingénierie biomédicale
    line("ING", "7111", 38_000_000, 160),
    line("ING", "7112", 1_600_000, 0),
    line("ING", "6125", 900_000, 0),
    line("ING", "6131", 3_200_000, 0),
    line("ING", "6136", 4_700_000, 90),
    line("ING", "6142", 1_500_000, 0),
    line("ING", "6161", 400_000, 0),
    line("ING", "6171", 13_000_000, 0),
    line("ING", "6176", 2_600_000, 0),
    line("ING", "6193", 2_900_000, 0),
    // Services centraux (charges only, support)
    line("SC", "6131", 2_400_000, 0),
    line("SC", "6142", 2_200_000, 260),
    line("SC", "6174", 9_600_000, 300),
    line("SC", "6176", 1_900_000, 300),
    ic("SC", "6137", 6_000_000, "HO"),
    line("SC", "6193", 1_100_000, 0),
    line("SC", "6311", 1_800_000, -400),
    line("SC", "6701", 4_500_000, 0),
    // Université B — Architecture: visiting lecturers overrun.
    line("ARC", "7111", 26_000_000, -120),
    line("ARC", "7112", 1_100_000, 0),
    line("ARC", "6125", 700_000, 0),
    line("ARC", "6131", 2_600_000, 0),
    line("ARC", "6136", 4_900_000, 1_200),
    line("ARC", "6161", 300_000, 0),
    line("ARC", "6171", 8_400_000, 0),
    line("ARC", "6176", 1_700_000, 0),
    ic("ARC", "6137", 2_400_000, "HO"),
    line("ARC", "6193", 1_600_000, 0),
    line("ARC", "6701", 1_100_000, 0),
    // Commerce (revenue only)
    line("COM", "7111", 18_500_000, 240),
    line("COM", "7112", 800_000, 0),
    // Clinique C — Hospitalisation: nursing payroll overrun.
    line("HOS", "7121", 64_000_000, 180),
    line("HOS", "6121", 14_500_000, 380),
    line("HOS", "6131", 4_800_000, 0),
    line("HOS", "6142", 3_600_000, 0),
    line("HOS", "6161", 700_000, 0),
    line("HOS", "6172", 22_500_000, 650),
    line("HOS", "6174", 4_200_000, 0),
    line("HOS", "6176", 5_300_000, 650),
    ic("HOS", "6137", 3_600_000, "HO"),
    line("HOS", "6193", 5_200_000, 0),
    line("HOS", "6311", 1_200_000, 0),
    line("HOS", "6701", 1_900_000, 0),
    // Consultations: activity below budget.
    line("CON", "7122", 21_000_000, -520),
    line("CON", "6121", 2_600_000, -300),
    line("CON", "6136", 7_800_000, -400),
    line("CON", "6172", 4_100_000, 0),
    line("CON", "6176", 800_000, 0),
    line("CON", "6193", 900_000, 0),
    // Holding — Siège: management fees invoiced to the subsidiaries.
    ic("SIE", "7127", 6_000_000, "UA"),
    ic("SIE", "7127", 2_400_000, "UB"),
    ic("SIE", "7127", 3_600_000, "CC"),
    line("SIE", "7180", 600_000, 0),
    line("SIE", "6131", 900_000, 0),
    line("SIE", "6142", 500_000, 0),
    line("SIE", "6174", 6_800_000, 120),
    line("SIE", "6176", 1_400_000, 120),
    line("SIE", "6193", 400_000, 0),
    line("SIE", "6311", 800_000, 0),
];

/// Monthly profile of fiscal year months (September → August), in percent.
pub const EDUCATION_REVENUE_PROFILE: [i64; 12] = [10, 10, 10, 10, 9, 9, 9, 9, 8, 8, 4, 4];
pub const EDUCATION_COST_PROFILE: [i64; 12] = [9, 9, 9, 9, 9, 9, 9, 8, 8, 8, 6, 7];
pub const FLAT_PROFILE: [i64; 12] = [8, 8, 9, 8, 8, 9, 8, 8, 9, 8, 8, 9];

/// Students per BU: (budget, actual).
pub const STUDENTS: [(&str, i64, i64); 5] = [
    ("MED", 1_400, 1_520),
    ("PHA", 800, 790),
    ("ING", 700, 712),
    ("ARC", 520, 505),
    ("COM", 480, 492),
];

/// Clinic beds and patient days (fiscal year-to-date, September → March).
pub const CLINIC_BEDS: i64 = 120;
pub const YTD_DAYS: i64 = 212;
pub const PATIENT_DAYS_BUDGET: i64 = 19_843; // 78.0 % occupancy
pub const PATIENT_DAYS_ACTUAL: i64 = 20_709; // 81.4 % occupancy

pub fn entity(code: &str) -> Option<&'static EntityDef> {
    ENTITIES.iter().find(|e| e.code == code)
}

pub fn bu(code: &str) -> Option<&'static BuDef> {
    BUS.iter().find(|b| b.code == code)
}

pub fn account(code: &str) -> Option<&'static AccountDef> {
    ACCOUNTS.iter().find(|a| a.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_sum_to_100() {
        for profile in [EDUCATION_REVENUE_PROFILE, EDUCATION_COST_PROFILE, FLAT_PROFILE] {
            assert_eq!(profile.iter().sum::<i64>(), 100);
        }
    }

    #[test]
    fn every_budget_line_references_known_objects() {
        for l in BUDGET_LINES {
            assert!(bu(l.bu).is_some(), "unknown BU {}", l.bu);
            assert!(account(l.account).is_some(), "unknown account {}", l.account);
            if let Some(p) = l.partner {
                assert!(entity(p).is_some());
            }
        }
    }

    #[test]
    fn budget_types_match_the_data() {
        for b in &BUS {
            let lines: Vec<_> = BUDGET_LINES.iter().filter(|l| l.bu == b.code).collect();
            let has_income = lines
                .iter()
                .any(|l| account(l.account).is_some_and(|a| a.family.is_income()));
            let has_costs = lines
                .iter()
                .any(|l| account(l.account).is_some_and(|a| !a.family.is_income()));
            let expected = match (has_income, has_costs) {
                (true, true) => BudgetType::Mixte,
                (true, false) => BudgetType::Produits,
                _ => BudgetType::Charges,
            };
            assert_eq!(b.budget_type, expected, "{}", b.code);
        }
    }

    #[test]
    fn intragroup_budget_is_reciprocal() {
        let revenue: i64 = BUDGET_LINES
            .iter()
            .filter(|l| l.account == IC_REVENUE_ACCOUNT)
            .map(|l| l.annual_mad)
            .sum();
        let charges: i64 = BUDGET_LINES
            .iter()
            .filter(|l| l.account == IC_CHARGE_ACCOUNT)
            .map(|l| l.annual_mad)
            .sum();
        assert_eq!(revenue, charges);
    }
}
