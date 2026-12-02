//! Roles × permissions × scopes — the PRD §13.1 matrix, coded **in one
//! place** (ARCHITECTURE §6.3) and tested row by row.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Role {
    /// Administrateur groupe.
    GroupAdmin,
    /// Contrôleur groupe.
    GroupController,
    /// Contrôleur d'entité.
    EntityController,
    /// Direction (DG, DAF, COMEX).
    Direction,
    /// Auditeur interne ou externe.
    Auditor,
}

impl Role {
    pub const ALL: [Role; 5] = [
        Role::GroupAdmin,
        Role::GroupController,
        Role::EntityController,
        Role::Direction,
        Role::Auditor,
    ];
}

/// One row of the PRD §13.1 matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Permission {
    /// Paramétrage de la structure, du plan de postes et des règles.
    ManageStructure,
    /// Gestion des utilisateurs et des rôles.
    ManageUsers,
    /// Import et modification des données.
    EditData,
    SubmitVersion,
    ValidateVersion,
    /// Verrouiller ou déverrouiller une version.
    LockVersion,
    ViewDashboards,
    Comment,
    /// Voir les salaires et les taux individuels.
    ViewSalaries,
    ShareExport,
    ViewAudit,
}

impl Permission {
    pub const ALL: [Permission; 11] = [
        Permission::ManageStructure,
        Permission::ManageUsers,
        Permission::EditData,
        Permission::SubmitVersion,
        Permission::ValidateVersion,
        Permission::LockVersion,
        Permission::ViewDashboards,
        Permission::Comment,
        Permission::ViewSalaries,
        Permission::ShareExport,
        Permission::ViewAudit,
    ];
}

/// What a role may do for a permission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Access {
    /// Everywhere.
    All,
    /// Only within the user's scope (entities and BUs).
    OwnScope,
    /// Read and reply only (Direction on comments).
    ReadAndReply,
    Denied,
}

/// PRD §13.1. The single source of truth for authorisations.
pub const fn access(role: Role, permission: Permission) -> Access {
    use Access::{All, Denied, OwnScope, ReadAndReply};
    use Permission as P;
    use Role as R;
    match (permission, role) {
        (P::ManageStructure, R::GroupAdmin | R::GroupController) => All,
        (P::ManageStructure, _) => Denied,
        (P::ManageUsers, R::GroupAdmin) => All,
        (P::ManageUsers, _) => Denied,
        (P::EditData | P::SubmitVersion, R::GroupAdmin | R::GroupController) => All,
        (P::EditData | P::SubmitVersion, R::EntityController) => OwnScope,
        (P::EditData | P::SubmitVersion, _) => Denied,
        (P::ValidateVersion, R::GroupAdmin | R::GroupController) => All,
        (P::ValidateVersion, _) => Denied,
        (P::LockVersion, R::GroupAdmin) => All,
        (P::LockVersion, _) => Denied,
        (P::ViewDashboards, R::GroupAdmin | R::GroupController | R::Auditor) => All,
        // Contrôleur d'entité: son périmètre ; Direction: périmètre attribué.
        (P::ViewDashboards, R::EntityController | R::Direction) => OwnScope,
        (P::Comment, R::GroupAdmin | R::GroupController) => All,
        (P::Comment, R::EntityController) => OwnScope,
        (P::Comment, R::Direction) => ReadAndReply,
        (P::Comment, R::Auditor) => Denied,
        (P::ViewSalaries, R::GroupAdmin | R::GroupController) => All,
        (P::ViewSalaries, _) => Denied,
        (P::ShareExport, R::GroupAdmin | R::GroupController) => All,
        (P::ShareExport, R::EntityController) => OwnScope,
        // Direction: désactivé par défaut (option prévue au PRD).
        (P::ShareExport, _) => Denied,
        (P::ViewAudit, R::GroupAdmin | R::GroupController | R::Auditor) => All,
        (P::ViewAudit, _) => Denied,
    }
}

/// Entities and BUs a user may see or act on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Scope {
    /// Whole group when true (entities and bus are then ignored).
    pub all: bool,
    pub entities: Vec<String>,
    /// BU codes (a BU grants its own data, not its entity's).
    pub bus: Vec<String>,
}

impl Scope {
    pub fn all() -> Self {
        Self {
            all: true,
            entities: Vec::new(),
            bus: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        !self.all && self.entities.is_empty() && self.bus.is_empty()
    }

    pub fn covers_entity(&self, entity: &str) -> bool {
        self.all || self.entities.iter().any(|e| e == entity)
    }

    /// True when the user sees at least one BU of the entity.
    pub fn touches_entity(&self, entity: &str, bus_of_entity: &[String]) -> bool {
        self.covers_entity(entity) || bus_of_entity.iter().any(|b| self.bus.contains(b))
    }

    pub fn covers_bu(&self, entity: &str, bu: &str) -> bool {
        self.covers_entity(entity) || self.bus.iter().any(|b| b == bu)
    }
}

/// What an action targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target<'a> {
    /// The whole project (settings, users…).
    Global,
    Entity(&'a str),
    Bu {
        entity: &'a str,
        bu: &'a str,
    },
}

/// Decides whether `role` with `scope` may exercise `permission` on
/// `target`. A scoped permission never grants a global action.
pub fn allowed(role: Role, scope: &Scope, permission: Permission, target: Target<'_>) -> bool {
    match access(role, permission) {
        Access::All | Access::ReadAndReply => true,
        Access::Denied => false,
        Access::OwnScope => match target {
            Target::Global => scope.all,
            Target::Entity(e) => scope.covers_entity(e),
            Target::Bu { entity, bu } => scope.covers_bu(entity, bu),
        },
    }
}

/// Scope rules per role: scoped roles need an explicit scope, and an
/// entity controller can never cover the whole group.
pub fn validate_scope(role: Role, scope: &Scope) -> Result<(), &'static str> {
    match role {
        Role::EntityController if scope.all => Err("security.scope.entityControllerAll"),
        Role::EntityController | Role::Direction if scope.is_empty() => Err("security.scope.required"),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Access::{All, Denied, OwnScope, ReadAndReply};
    use Permission as P;

    /// PRD §13.1, transcribed column by column:
    /// [GroupAdmin, GroupController, EntityController, Direction, Auditor].
    const MATRIX: [(Permission, [Access; 5]); 11] = [
        (P::ManageStructure, [All, All, Denied, Denied, Denied]),
        (P::ManageUsers, [All, Denied, Denied, Denied, Denied]),
        (P::EditData, [All, All, OwnScope, Denied, Denied]),
        (P::SubmitVersion, [All, All, OwnScope, Denied, Denied]),
        (P::ValidateVersion, [All, All, Denied, Denied, Denied]),
        (P::LockVersion, [All, Denied, Denied, Denied, Denied]),
        (P::ViewDashboards, [All, All, OwnScope, OwnScope, All]),
        (P::Comment, [All, All, OwnScope, ReadAndReply, Denied]),
        (P::ViewSalaries, [All, All, Denied, Denied, Denied]),
        (P::ShareExport, [All, All, OwnScope, Denied, Denied]),
        (P::ViewAudit, [All, All, Denied, Denied, All]),
    ];

    #[test]
    fn matrix_matches_prd_row_by_row() {
        for (permission, row) in MATRIX {
            for (role, expected) in Role::ALL.iter().zip(row) {
                assert_eq!(access(*role, permission), expected, "{permission:?} × {role:?}");
            }
        }
        // Every permission is covered by the transcription.
        assert_eq!(MATRIX.len(), Permission::ALL.len());
    }

    fn scope_ua() -> Scope {
        Scope {
            all: false,
            entities: vec!["UA".into()],
            bus: vec!["HOS".into()],
        }
    }

    #[test]
    fn scoped_permissions_stop_at_the_scope() {
        let s = scope_ua();
        let r = Role::EntityController;
        assert!(allowed(r, &s, P::EditData, Target::Entity("UA")));
        assert!(allowed(
            r,
            &s,
            P::EditData,
            Target::Bu {
                entity: "UA",
                bu: "MED"
            }
        ));
        assert!(allowed(
            r,
            &s,
            P::EditData,
            Target::Bu {
                entity: "CC",
                bu: "HOS"
            }
        ));
        assert!(!allowed(r, &s, P::EditData, Target::Entity("CC")));
        assert!(!allowed(
            r,
            &s,
            P::EditData,
            Target::Bu {
                entity: "CC",
                bu: "CON"
            }
        ));
        assert!(!allowed(r, &s, P::EditData, Target::Global));
        assert!(!allowed(r, &s, P::ManageStructure, Target::Entity("UA")));
    }

    #[test]
    fn direction_reads_but_never_writes() {
        let s = Scope::all();
        for p in [
            P::ManageStructure,
            P::ManageUsers,
            P::EditData,
            P::SubmitVersion,
            P::ValidateVersion,
            P::LockVersion,
        ] {
            assert!(!allowed(Role::Direction, &s, p, Target::Global), "{p:?}");
        }
        assert!(allowed(
            Role::Direction,
            &s,
            P::ViewDashboards,
            Target::Entity("CC")
        ));
    }

    #[test]
    fn scope_validation() {
        assert!(validate_scope(Role::EntityController, &Scope::all()).is_err());
        assert!(validate_scope(Role::EntityController, &Scope::default()).is_err());
        assert!(validate_scope(Role::EntityController, &scope_ua()).is_ok());
        assert!(validate_scope(Role::GroupController, &Scope::default()).is_ok());
    }
}
