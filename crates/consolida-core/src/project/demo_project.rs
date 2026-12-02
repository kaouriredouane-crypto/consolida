//! Demo project (EX-F05): the fictitious « Groupe Atlas » with one user per
//! role. Demo passwords are public, so the demo uses light KDF parameters;
//! real projects always use `KdfParams::PRODUCTION`.

use super::memory::MemoryRepository;
use super::model::{BusinessUnit, Entity, ProjectMode, User};
use super::service::{NewProject, ProjectService, ServiceResult};
use crate::demo::data::{BuRole, BudgetType, Sector, BUS, ENTITIES, HOLDING_NAME};
use crate::security::crypto::KdfParams;
use crate::security::permissions::{Role, Scope};

/// Password of every demo account (shown on the login screen of the demo).
pub const DEMO_PASSWORD: &str = "Atlas-Demo-2026!";

/// Demo accounts: (login, display name, role, scoped entity).
pub const DEMO_USERS: [(&str, &str, Role, Option<&str>); 5] = [
    ("admin", "Administrateur groupe", Role::GroupAdmin, None),
    (
        "cg.groupe",
        "Contrôle de gestion groupe",
        Role::GroupController,
        None,
    ),
    (
        "ctrl.ua",
        "Contrôleur Université Atlas",
        Role::EntityController,
        Some("UA"),
    ),
    ("direction", "Direction générale", Role::Direction, None),
    ("auditeur", "Auditeur externe", Role::Auditor, None),
];

fn sector(s: Sector) -> &'static str {
    match s {
        Sector::HigherEducation => "HIGHER_EDUCATION",
        Sector::Health => "HEALTH",
        Sector::Holding => "HOLDING",
    }
}

/// Builds the demo project and opens a session for its administrator.
pub fn open_demo(now_ms: i64) -> ServiceResult<ProjectService> {
    let p = NewProject {
        holding_name: HOLDING_NAME.to_owned(),
        mode: ProjectMode::Full,
        currency: "MAD".into(),
        language: "fr".into(),
        admin_login: "admin".into(),
        admin_name: "Administrateur groupe".into(),
        password: DEMO_PASSWORD.into(),
    };
    let (mut service, _recovery) =
        ProjectService::create(Box::new(MemoryRepository::new()), p, KdfParams::TEST, now_ms)?;
    for e in &ENTITIES {
        service.save_entity(
            Entity {
                code: e.code.into(),
                name: e.name.into(),
                sector: sector(e.sector).into(),
                currency: "MAD".into(),
                fy_start_month: u32::from(e.fy_start_month),
                ownership_bps: e.ownership_bps as i32,
                in_scope_from: None,
                in_scope_to: None,
                active: true,
            },
            now_ms,
        )?;
    }
    for b in &BUS {
        service.save_business_unit(
            BusinessUnit {
                code: b.code.into(),
                name: b.name.into(),
                entity: b.entity.into(),
                budget_type: match b.budget_type {
                    BudgetType::Charges => "CHARGES",
                    BudgetType::Produits => "PRODUITS",
                    BudgetType::Mixte => "MIXTE",
                }
                .into(),
                role: if b.role == BuRole::Support {
                    "SUPPORT"
                } else {
                    "PRODUCTIVE"
                }
                .into(),
                owner: b.owner.into(),
                active: true,
            },
            now_ms,
        )?;
    }
    // Other accounts use the demo password without a forced change, so
    // that every role can be tried at once.
    for (login, name, role, entity) in DEMO_USERS.iter().skip(1) {
        let scope = match entity {
            Some(e) => Scope {
                all: false,
                entities: vec![(*e).to_owned()],
                bus: vec![],
            },
            None => Scope::all(),
        };
        service.create_user(
            super::service::NewUser {
                login: (*login).into(),
                display_name: (*name).into(),
                role: *role,
                scope,
                temporary_password: DEMO_PASSWORD.into(),
            },
            now_ms,
        )?;
        let repo = service.repository_mut();
        let mut users: Vec<User> = repo.users().unwrap_or_default();
        if let Some(u) = users.iter_mut().find(|u| u.login == *login) {
            u.must_change_password = false;
            let _ = repo.upsert_user(u);
        }
    }
    if let Some(mut meta) = service.repository_mut().meta().ok().flatten() {
        meta.demo = true;
        let _ = service.repository_mut().set_meta(&meta);
    }
    Ok(service)
}
