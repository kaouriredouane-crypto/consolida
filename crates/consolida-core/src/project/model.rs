//! Project data model (ARCHITECTURE §3.1–3.2), phase 1 subset.

use serde::{Deserialize, Serialize};

use crate::security::permissions::{Role, Scope};

pub const SCHEMA_VERSION: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ProjectMode {
    Full,
    Pedagogy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProjectMeta {
    pub schema_version: u32,
    pub holding_name: String,
    pub mode: ProjectMode,
    pub currency: String,
    pub language: String,
    pub created_at: String,
    /// Inactivity before automatic lock, in minutes (EX-SEC03).
    pub idle_minutes: u32,
    /// True for the demo project (known passwords, light KDF).
    pub demo: bool,
    /// Accent colour of the holding (`#RRGGBB`), EX-P01.
    #[serde(default)]
    pub accent: Option<String>,
    /// What an unmapped import line does: `BLOCK` or `TO_CLASSIFY` (EX-P13).
    #[serde(default = "default_unmapped_policy")]
    pub unmapped_policy: String,
    /// The first-setup assistant (EX-F04) was completed or skipped.
    #[serde(default)]
    pub setup_done: bool,
}

fn default_unmapped_policy() -> String {
    "BLOCK".to_owned()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct User {
    pub login: String,
    pub display_name: String,
    pub role: Role,
    pub scope: Scope,
    pub active: bool,
    pub must_change_password: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Entity {
    pub code: String,
    pub name: String,
    /// Open list (EX-P02): HIGHER_EDUCATION, HEALTH, SERVICES, INDUSTRY…
    pub sector: String,
    pub currency: String,
    pub fy_start_month: u32,
    pub ownership_bps: i32,
    pub in_scope_from: Option<String>,
    pub in_scope_to: Option<String>,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BusinessUnit {
    pub code: String,
    pub name: String,
    pub entity: String,
    /// `CHARGES`, `PRODUITS` or `MIXTE` (EX-P03).
    pub budget_type: String,
    /// `PRODUCTIVE` or `SUPPORT`.
    pub role: String,
    pub owner: String,
    pub active: bool,
}

pub const SECTORS: [&str; 8] = [
    "HIGHER_EDUCATION",
    "HEALTH",
    "SERVICES",
    "INDUSTRY",
    "TRADE",
    "REAL_ESTATE",
    "HOLDING",
    "OTHER",
];
pub const BUDGET_TYPES: [&str; 3] = ["CHARGES", "PRODUITS", "MIXTE"];
pub const BU_ROLES: [&str; 2] = ["PRODUCTIVE", "SUPPORT"];

fn valid_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 20
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn valid_text(text: &str, max: usize) -> bool {
    !text.trim().is_empty() && text.chars().count() <= max && !text.chars().any(char::is_control)
}

/// Validation of inputs coming from the interface (ARCHITECTURE §4).
impl Entity {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !valid_code(&self.code) {
            return Err("validation.code");
        }
        if !valid_text(&self.name, 120) {
            return Err("validation.name");
        }
        if !valid_text(&self.sector, 40) {
            return Err("validation.sector");
        }
        if self.currency.len() != 3 || !self.currency.chars().all(|c| c.is_ascii_uppercase()) {
            return Err("validation.currency");
        }
        if !(1..=12).contains(&self.fy_start_month) {
            return Err("validation.fyStartMonth");
        }
        if !(0..=10_000).contains(&self.ownership_bps) {
            return Err("validation.ownership");
        }
        Ok(())
    }
}

impl BusinessUnit {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !valid_code(&self.code) || !valid_code(&self.entity) {
            return Err("validation.code");
        }
        if !valid_text(&self.name, 120) {
            return Err("validation.name");
        }
        if !BUDGET_TYPES.contains(&self.budget_type.as_str()) {
            return Err("validation.budgetType");
        }
        if !BU_ROLES.contains(&self.role.as_str()) {
            return Err("validation.buRole");
        }
        if self.owner.chars().count() > 120 || self.owner.chars().any(char::is_control) {
            return Err("validation.owner");
        }
        Ok(())
    }
}

pub fn valid_login(login: &str) -> bool {
    (3..=32).contains(&login.len())
        && login
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

pub fn valid_display_name(name: &str) -> bool {
    valid_text(name, 80)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity() -> Entity {
        Entity {
            code: "UA".into(),
            name: "Université A".into(),
            sector: "HIGHER_EDUCATION".into(),
            currency: "MAD".into(),
            fy_start_month: 9,
            ownership_bps: 10_000,
            in_scope_from: None,
            in_scope_to: None,
            active: true,
        }
    }

    #[test]
    fn validates_entities() {
        assert!(entity().validate().is_ok());
        assert_eq!(
            Entity {
                code: "U A".into(),
                ..entity()
            }
            .validate(),
            Err("validation.code")
        );
        assert_eq!(
            Entity {
                fy_start_month: 13,
                ..entity()
            }
            .validate(),
            Err("validation.fyStartMonth")
        );
        assert_eq!(
            Entity {
                currency: "mad".into(),
                ..entity()
            }
            .validate(),
            Err("validation.currency")
        );
        assert_eq!(
            Entity {
                name: "\u{7}".into(),
                ..entity()
            }
            .validate(),
            Err("validation.name")
        );
    }

    #[test]
    fn validates_logins() {
        assert!(valid_login("ctrl.ua"));
        assert!(!valid_login("a b"));
        assert!(!valid_login("ab"));
    }
}
