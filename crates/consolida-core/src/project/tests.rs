//! Security and permission tests of the project service (phase 1
//! acceptance criteria, storage-independent part).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::memory::MemoryRepository;
use super::model::{BusinessUnit, Entity, ProjectMode};
use super::service::{NewProject, NewUser, ProjectService, ProjectState, UserUpdate};
use crate::security::crypto::KdfParams;
use crate::security::permissions::{Role, Scope};

const T: i64 = 1_798_761_600_000;
const PW: &str = "Budget-Atlas-2027!";

fn new_project() -> (ProjectService, String) {
    let p = NewProject {
        holding_name: "Holding Test".into(),
        mode: ProjectMode::Full,
        currency: "MAD".into(),
        language: "fr".into(),
        admin_login: "Admin".into(),
        admin_name: "Admin Groupe".into(),
        password: PW.into(),
    };
    let (s, recovery) =
        ProjectService::create(Box::new(MemoryRepository::new()), p, KdfParams::TEST, T).unwrap();
    (s, recovery.to_string())
}

fn entity(code: &str) -> Entity {
    Entity {
        code: code.into(),
        name: format!("Entité {code}"),
        sector: "SERVICES".into(),
        currency: "MAD".into(),
        fy_start_month: 1,
        ownership_bps: 10_000,
        in_scope_from: None,
        in_scope_to: None,
        active: true,
    }
}

fn bu(code: &str, entity: &str) -> BusinessUnit {
    BusinessUnit {
        code: code.into(),
        name: format!("BU {code}"),
        entity: entity.into(),
        budget_type: "MIXTE".into(),
        role: "PRODUCTIVE".into(),
        owner: String::new(),
        active: true,
    }
}

#[test]
fn creation_opens_a_session_and_journals_it() {
    let (mut s, recovery) = new_project();
    assert_eq!(recovery.split('-').count(), 13);
    let status = s.status();
    assert_eq!(status.state, ProjectState::Open);
    assert_eq!(status.session.unwrap().role, Role::GroupAdmin);
    let audit = s.audit_page(0, 10, T).unwrap();
    assert_eq!(audit.total, 2);
    assert!(s.audit_verify(T).unwrap().intact);
}

#[test]
fn weak_password_is_refused_at_creation() {
    let p = NewProject {
        holding_name: "H".into(),
        mode: ProjectMode::Full,
        currency: "MAD".into(),
        language: "fr".into(),
        admin_login: "admin".into(),
        admin_name: "A".into(),
        password: "court".into(),
    };
    let e = ProjectService::create(Box::new(MemoryRepository::new()), p, KdfParams::TEST, T)
        .err()
        .unwrap();
    assert_eq!(e.code, "WEAK_PASSWORD");
}

#[test]
fn lock_wipes_access_until_the_right_password() {
    let (mut s, _) = new_project();
    s.lock(T);
    assert_eq!(s.status().state, ProjectState::Locked);
    assert!(s.status().meta.is_none(), "nothing readable while locked");
    assert_eq!(s.structure(T).unwrap_err().code, "LOCKED");
    assert_eq!(
        s.login("admin", "mauvais mot de passe", T).unwrap_err().code,
        "AUTH_FAILED"
    );
    assert!(s.login("ADMIN", PW, T + 1_000).is_ok());
    assert_eq!(s.status().state, ProjectState::Open);
}

#[test]
fn five_wrong_passwords_impose_a_growing_delay() {
    let (mut s, _) = new_project();
    s.lock(T);
    let mut now = T;
    let mut delays = Vec::new();
    for _ in 0..5 {
        let e = s.login("admin", "wrong-wrong-wrong", now).unwrap_err();
        let d: i64 = e.details.unwrap().parse().unwrap();
        delays.push(d);
        // Trying again before the delay is refused without checking.
        assert_eq!(s.login("admin", PW, now + 1).unwrap_err().code, "THROTTLED");
        now += d;
    }
    assert!(delays.windows(2).all(|w| w[1] > w[0]), "{delays:?}");
    assert!(s.login("admin", PW, now).is_ok());
}

#[test]
fn recovery_key_resets_the_admin_password() {
    let (mut s, recovery) = new_project();
    s.lock(T);
    let new_pw = "Nouveau-Mot-De-Passe-2027";
    assert_eq!(
        s.recover("admin", "AAAA-BBBB", new_pw, T).unwrap_err().code,
        "AUTH_FAILED"
    );
    assert!(s
        .recover("admin", &recovery.to_lowercase(), new_pw, T + 5_000)
        .is_ok());
    s.lock(T + 6_000);
    assert_eq!(s.login("admin", PW, T + 7_000).unwrap_err().code, "AUTH_FAILED");
    assert!(s.login("admin", new_pw, T + 60_000).is_ok());
}

#[test]
fn recovery_key_lists_the_administrators_for_a_forgotten_login() {
    let (mut s, recovery) = new_project();
    s.create_user(
        NewUser {
            login: "direction".into(),
            display_name: "Direction".into(),
            role: Role::Direction,
            scope: Scope::all(),
            temporary_password: PW.into(),
        },
        T,
    )
    .unwrap();
    // Refused while a session is open: the list is for the login screen.
    assert_eq!(s.recovery_admins(&recovery, T).unwrap_err().code, "FORBIDDEN");
    s.lock(T);
    // A wrong key reveals nothing and counts as a failed attempt.
    assert_eq!(s.recovery_admins("AAAA-BBBB", T).unwrap_err().code, "AUTH_FAILED");
    assert_eq!(s.recovery_admins(&recovery, T + 1).unwrap_err().code, "THROTTLED");
    // The right key lists the active administrators only (logins are stored
    // in lower case), and leaves the project locked.
    let admins = s.recovery_admins(&recovery.to_lowercase(), T + 5_000).unwrap();
    assert_eq!(admins.len(), 1);
    assert_eq!(admins[0].login, "admin");
    assert_eq!(admins[0].display_name, "Admin Groupe");
    assert_eq!(s.status().state, ProjectState::Locked);
    // The login found is then used with the same key to set a new password,
    // and the reading is in the hash-chained journal.
    let new_pw = "Nouveau-Mot-De-Passe-2027";
    s.recover(&admins[0].login, &recovery, new_pw, T + 6_000).unwrap();
    let page = s.audit_page(0, 50, T + 7_000).unwrap();
    assert!(page.entries.iter().any(|e| e.action == "RECOVERY_ADMINS_LISTED"));
    assert!(s.audit_verify(T + 7_000).unwrap().intact);
}

#[test]
fn recovery_with_an_unknown_login_leaves_the_project_locked() {
    let (mut s, recovery) = new_project();
    s.lock(T);
    let e = s
        .recover("inconnu", &recovery, "Nouveau-Mot-De-Passe-2027", T)
        .unwrap_err();
    assert_eq!(e.code, "NOT_FOUND");
    assert_eq!(s.status().state, ProjectState::Locked);
    assert_eq!(s.login("admin", PW, T + 1).map(|_| ()), Ok(()));
}

#[test]
fn inactivity_locks_the_project() {
    let (mut s, _) = new_project();
    assert!(s.touch(T + 9 * 60_000).is_ok());
    assert_eq!(s.touch(T + 20 * 60_000).unwrap_err().code, "LOCKED");
    assert_eq!(s.status().state, ProjectState::Locked);
}

fn with_users() -> ProjectService {
    let (mut s, _) = new_project();
    for code in ["UA", "CC"] {
        s.save_entity(entity(code), T).unwrap();
    }
    s.save_business_unit(bu("MED", "UA"), T).unwrap();
    s.save_business_unit(bu("HOS", "CC"), T).unwrap();
    s.save_business_unit(bu("CON", "CC"), T).unwrap();
    let mk = |s: &mut ProjectService, login: &str, role, scope| {
        s.create_user(
            NewUser {
                login: login.into(),
                display_name: login.into(),
                role,
                scope,
                temporary_password: PW.into(),
            },
            T,
        )
        .unwrap();
    };
    mk(
        &mut s,
        "ctrl.ua",
        Role::EntityController,
        Scope {
            all: false,
            entities: vec!["UA".into()],
            bus: vec!["HOS".into()],
        },
    );
    mk(&mut s, "direction", Role::Direction, Scope::all());
    mk(&mut s, "auditeur", Role::Auditor, Scope::all());
    s.lock(T);
    s
}

fn login_changed(s: &mut ProjectService, login: &str) {
    s.login(login, PW, T).unwrap();
    assert_eq!(s.structure(T).unwrap_err().code, "MUST_CHANGE_PASSWORD");
    s.change_password(PW, "Mon-Propre-Mot-2027", T).unwrap();
}

#[test]
fn entity_controller_sees_only_its_scope() {
    let mut s = with_users();
    login_changed(&mut s, "ctrl.ua");
    let view = s.structure(T).unwrap();
    let codes: Vec<(String, Vec<String>)> = view
        .entities
        .iter()
        .map(|n| {
            (
                n.entity.code.clone(),
                n.bus.iter().map(|b| b.code.clone()).collect(),
            )
        })
        .collect();
    assert_eq!(
        codes,
        vec![
            ("UA".into(), vec!["MED".into()]),
            ("CC".into(), vec!["HOS".into()])
        ]
    );
    assert!(!view.can_edit);
    assert_eq!(s.save_entity(entity("UA"), T).unwrap_err().code, "FORBIDDEN");
    assert_eq!(s.list_users(T).unwrap_err().code, "FORBIDDEN");
    assert_eq!(s.audit_page(0, 10, T).unwrap_err().code, "FORBIDDEN");
}

#[test]
fn direction_cannot_modify_anything() {
    let mut s = with_users();
    login_changed(&mut s, "direction");
    let view = s.structure(T).unwrap();
    assert_eq!(view.entities.len(), 2);
    assert!(!view.can_edit);
    assert_eq!(s.save_entity(entity("ZZ"), T).unwrap_err().code, "FORBIDDEN");
    assert_eq!(
        s.save_business_unit(bu("ZZ", "UA"), T).unwrap_err().code,
        "FORBIDDEN"
    );
    let new_user = NewUser {
        login: "pirate".into(),
        display_name: "x".into(),
        role: Role::GroupAdmin,
        scope: Scope::all(),
        temporary_password: PW.into(),
    };
    assert_eq!(s.create_user(new_user, T).unwrap_err().code, "FORBIDDEN");
}

#[test]
fn denied_attempts_are_journaled_and_auditor_verifies() {
    let mut s = with_users();
    login_changed(&mut s, "direction");
    let _ = s.save_entity(entity("ZZ"), T);
    s.lock(T);
    login_changed(&mut s, "auditeur");
    let page = s.audit_page(0, 50, T).unwrap();
    assert!(page
        .entries
        .iter()
        .any(|e| e.action == "DENIED" && e.user == "direction"));
    assert!(s.audit_verify(T).unwrap().intact);
    assert_eq!(s.list_users(T).unwrap_err().code, "FORBIDDEN");
}

#[test]
fn manual_alteration_of_the_journal_is_detected() {
    let (mut s, _) = new_project();
    s.save_entity(entity("UA"), T).unwrap();
    s.save_entity(
        Entity {
            name: "Renommée".into(),
            ..entity("UA")
        },
        T,
    )
    .unwrap();
    let repo = s
        .repository_mut()
        .as_any_mut()
        .downcast_mut::<MemoryRepository>()
        .unwrap();
    let log = repo.audit_mut().unwrap();
    log[2].after = Some("{\"name\":\"falsifié\"}".into());
    let check = s.audit_verify(T).unwrap();
    assert!(!check.intact);
    assert_eq!(check.first_break, Some(3));
}

#[test]
fn account_rules() {
    let mut s = with_users();
    s.login("admin", PW, T).unwrap();
    // The last administrator cannot be demoted or disabled.
    let demote = UserUpdate {
        login: "admin".into(),
        display_name: "Admin".into(),
        role: Role::GroupController,
        scope: Scope::all(),
        active: true,
    };
    assert_eq!(s.update_user(demote, T).unwrap_err().code, "CONFLICT");
    // A disabled account can no longer log in.
    let disable = UserUpdate {
        login: "direction".into(),
        display_name: "direction".into(),
        role: Role::Direction,
        scope: Scope::all(),
        active: false,
    };
    s.update_user(disable, T).unwrap();
    s.lock(T);
    assert_eq!(s.login("direction", PW, T).unwrap_err().code, "AUTH_FAILED");
    // Entity controllers cannot receive the whole group.
    s.login("admin", PW, T + 5_000).unwrap();
    let bad = NewUser {
        login: "ctrl.x".into(),
        display_name: "x".into(),
        role: Role::EntityController,
        scope: Scope::all(),
        temporary_password: PW.into(),
    };
    assert_eq!(s.create_user(bad, T + 5_000).unwrap_err().code, "INVALID_INPUT");
}

#[test]
fn demo_project_has_one_account_per_role() {
    let mut demo = open_demo(T).unwrap();
    assert_eq!(demo.list_users(T).unwrap().len(), 5);
    assert_eq!(demo.structure(T).unwrap().entities.len(), 4);
    demo.lock(T);
    demo.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    let view = demo.structure(T).unwrap();
    assert_eq!(view.entities.len(), 1);
    assert_eq!(view.entities[0].entity.code, "UA");
}
