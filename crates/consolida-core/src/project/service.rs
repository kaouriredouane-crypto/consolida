//! Project service: creation, login, lock, users, structure and audit.
//! Every rule of CLAUDE.md §7 that does not depend on the storage lives
//! here, so that the desktop (SQLCipher) and the browser demo (memory)
//! behave identically.

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::model::{
    valid_display_name, valid_login, BusinessUnit, Entity, ProjectMeta, ProjectMode, User, SCHEMA_VERSION,
};
use super::repository::{Repository, StoreError};
use super::time::iso8601;
use crate::audit::{self, AuditCheck, AuditEntry};
use crate::error::AppError;
use crate::security::crypto::{self, EnvelopeKind, KdfParams, SecretKey};
use crate::security::password;
use crate::security::permissions::{
    access, allowed, validate_scope, Access, Permission, Role, Scope, Target,
};
use crate::security::throttle::Throttle;

pub type ServiceResult<T> = Result<T, AppError>;

fn err(code: &str, key: &str) -> AppError {
    AppError::new(code, key, None)
}

fn store(e: StoreError) -> AppError {
    match e {
        StoreError::Locked => err("LOCKED", "errors.locked"),
        StoreError::Version(v) => AppError::new("STORE", "errors.version", Some(v.to_string())),
        StoreError::Io(d) => AppError::new("STORE", "errors.store", Some(d)),
    }
}

/// Storage error as an application error (demo seeding).
pub(crate) fn store_error(e: StoreError) -> AppError {
    store(e)
}

fn forbidden() -> AppError {
    err("FORBIDDEN", "errors.forbidden")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NewProject {
    pub holding_name: String,
    pub mode: ProjectMode,
    pub currency: String,
    pub language: String,
    pub admin_login: String,
    pub admin_name: String,
    pub password: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Grant {
    pub permission: Permission,
    pub access: Access,
}

/// An administrator shown to the holder of the recovery key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RecoveryAdmin {
    pub login: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SessionInfo {
    pub login: String,
    pub display_name: String,
    pub role: Role,
    pub scope: Scope,
    pub must_change_password: bool,
    pub grants: Vec<Grant>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ProjectState {
    None,
    Locked,
    Open,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProjectStatus {
    pub state: ProjectState,
    /// File name (or « demo »), known while locked.
    pub label: String,
    /// Known only once unlocked (the name is encrypted).
    pub meta: Option<ProjectMeta>,
    pub session: Option<SessionInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NewUser {
    pub login: String,
    pub display_name: String,
    pub role: Role,
    pub scope: Scope,
    pub temporary_password: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct UserUpdate {
    pub login: String,
    pub display_name: String,
    pub role: Role,
    pub scope: Scope,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AuditPage {
    pub entries: Vec<AuditEntry>,
    pub total: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct EntityNode {
    pub entity: Entity,
    pub bus: Vec<BusinessUnit>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StructureView {
    pub holding_name: String,
    pub entities: Vec<EntityNode>,
    pub can_edit: bool,
}

struct Session {
    user: User,
    key: SecretKey,
}

pub struct ProjectService {
    repo: Box<dyn Repository>,
    kdf: KdfParams,
    session: Option<Session>,
    throttle: Throttle,
    last_activity: i64,
    idle_ms: i64,
    /// Sheet being imported (wizard open), never written to disk.
    staged: Option<import_ops::Staged>,
    /// Interned dataset and last consolidation results.
    cache: consolidation_ops::Cache,
}

fn grants(role: Role) -> Vec<Grant> {
    Permission::ALL
        .iter()
        .map(|p| Grant {
            permission: *p,
            access: access(role, *p),
        })
        .collect()
}

fn info(user: &User) -> SessionInfo {
    SessionInfo {
        login: user.login.clone(),
        display_name: user.display_name.clone(),
        role: user.role,
        scope: user.scope.clone(),
        must_change_password: user.must_change_password,
        grants: grants(user.role),
    }
}

fn json<T: Serialize>(value: &T) -> Option<String> {
    serde_json::to_string(value).ok()
}

fn check_password(pw: &str) -> ServiceResult<()> {
    if password::strength(pw).acceptable {
        Ok(())
    } else {
        Err(err("WEAK_PASSWORD", "errors.weakPassword"))
    }
}

impl ProjectService {
    /// Creates a new project in an empty repository and opens a session
    /// for its administrator. Returns the recovery key, to show **once**.
    pub fn create(
        mut repo: Box<dyn Repository>,
        p: NewProject,
        kdf: KdfParams,
        now_ms: i64,
    ) -> ServiceResult<(Self, Zeroizing<String>)> {
        if !valid_login(&p.admin_login) || !valid_display_name(&p.admin_name) {
            return Err(AppError::invalid_input("admin login or name"));
        }
        if !valid_display_name(&p.holding_name) || p.currency.len() != 3 {
            return Err(AppError::invalid_input("holding name or currency"));
        }
        check_password(&p.password)?;
        let key = crypto::new_data_key()
            .map_err(|e| AppError::new("CRYPTO", "errors.crypto", Some(e.to_string())))?;
        let recovery = crypto::new_recovery_key().map_err(|_| err("CRYPTO", "errors.crypto"))?;
        let login = p.admin_login.to_lowercase();
        let wrap = |secret: &[u8], kind, owner: &str| {
            crypto::wrap(&key, secret, kind, owner, kdf).map_err(|_| err("CRYPTO", "errors.crypto"))
        };
        repo.put_envelope(wrap(p.password.as_bytes(), EnvelopeKind::Password, &login)?)
            .map_err(store)?;
        repo.put_envelope(wrap(
            crypto::normalize_recovery_key(&recovery).as_bytes(),
            EnvelopeKind::Recovery,
            "",
        )?)
        .map_err(store)?;
        repo.initialize(&key).map_err(store)?;
        let created_at = iso8601(now_ms);
        let meta = ProjectMeta {
            schema_version: SCHEMA_VERSION,
            holding_name: p.holding_name.trim().to_owned(),
            mode: p.mode,
            currency: p.currency.to_uppercase(),
            language: p.language,
            created_at: created_at.clone(),
            idle_minutes: 10,
            demo: false,
            accent: None,
            unmapped_policy: "BLOCK".to_owned(),
            setup_done: false,
        };
        repo.set_meta(&meta).map_err(store)?;
        let admin = User {
            login,
            display_name: p.admin_name.trim().to_owned(),
            role: Role::GroupAdmin,
            scope: Scope::all(),
            active: true,
            must_change_password: false,
            created_at,
        };
        repo.upsert_user(&admin).map_err(store)?;
        let mut service = Self::open(repo, kdf);
        service.session = Some(Session {
            user: admin.clone(),
            key,
        });
        service.last_activity = now_ms;
        service.audit(
            now_ms,
            "PROJECT_CREATE",
            "project",
            &meta.holding_name,
            None::<&()>,
            Some(&meta),
        )?;
        service.audit(
            now_ms,
            "USER_CREATE",
            "user",
            &admin.login,
            None::<&()>,
            Some(&admin),
        )?;
        Ok((service, recovery))
    }

    /// Wraps an existing repository; the project starts locked.
    pub fn open(repo: Box<dyn Repository>, kdf: KdfParams) -> Self {
        Self {
            repo,
            kdf,
            session: None,
            throttle: Throttle::default(),
            last_activity: 0,
            idle_ms: 10 * 60_000,
            staged: None,
            cache: consolidation_ops::Cache::default(),
        }
    }

    pub fn status(&self) -> ProjectStatus {
        let open = self.session.is_some() && self.repo.is_unlocked();
        ProjectStatus {
            state: if open {
                ProjectState::Open
            } else {
                ProjectState::Locked
            },
            label: self.repo.label(),
            meta: if open {
                self.repo.meta().ok().flatten()
            } else {
                None
            },
            session: if open {
                self.session.as_ref().map(|s| info(&s.user))
            } else {
                None
            },
        }
    }

    pub fn repository_mut(&mut self) -> &mut dyn Repository {
        self.repo.as_mut()
    }

    /// Login = unlocking the user's own key envelope (ARCHITECTURE §6.2).
    pub fn login(&mut self, login: &str, secret: &str, now_ms: i64) -> ServiceResult<SessionInfo> {
        let login = login.trim().to_lowercase();
        let wait = self.throttle.retry_after(&login, now_ms);
        if wait > 0 {
            return Err(AppError::new(
                "THROTTLED",
                "errors.throttled",
                Some(wait.to_string()),
            ));
        }
        let envelope = self
            .repo
            .envelopes()
            .into_iter()
            .find(|e| e.kind == EnvelopeKind::Password && e.owner == login);
        let key = match envelope.map(|e| crypto::unwrap(&e, secret.as_bytes())) {
            Some(Ok(key)) => key,
            _ => return Err(self.failed(&login, now_ms)),
        };
        self.open_session(&login, key, now_ms, "LOGIN")
    }

    /// Emergency access with the recovery key: sets a new password for an
    /// administrator (EX-SEC03).
    pub fn recover(
        &mut self,
        login: &str,
        recovery_key: &str,
        new_password: &str,
        now_ms: i64,
    ) -> ServiceResult<SessionInfo> {
        let login = login.trim().to_lowercase();
        check_password(new_password)?;
        let key = self.recovery_master_key(recovery_key, now_ms)?;
        self.repo.unlock(&key).map_err(store)?;
        let user = match self.find_user(&login) {
            Ok(user) => user,
            Err(e) => {
                self.repo.lock();
                return Err(e);
            }
        };
        if user.role != Role::GroupAdmin || !user.active {
            self.repo.lock();
            return Err(err("FORBIDDEN", "errors.recoveryAdminOnly"));
        }
        let envelope = crypto::wrap(
            &key,
            new_password.as_bytes(),
            EnvelopeKind::Password,
            &login,
            self.kdf,
        )
        .map_err(|_| err("CRYPTO", "errors.crypto"))?;
        self.repo.put_envelope(envelope).map_err(store)?;
        self.throttle.succeed("#recovery");
        self.open_session(&login, key, now_ms, "RECOVERY_LOGIN")
    }

    /// Lists the active group administrators to whoever holds the recovery
    /// key, so that a forgotten administrator login can be found before
    /// `recover` (EX-SEC03). The key already opens the whole project, so
    /// showing the logins weakens nothing; the reading is journaled and the
    /// project is locked again at once.
    pub fn recovery_admins(&mut self, recovery_key: &str, now_ms: i64) -> ServiceResult<Vec<RecoveryAdmin>> {
        if self.session.is_some() {
            return Err(err("FORBIDDEN", "errors.forbidden"));
        }
        let key = self.recovery_master_key(recovery_key, now_ms)?;
        self.repo.unlock(&key).map_err(store)?;
        let listed = self.repo.users().map_err(store).map(|users| {
            users
                .into_iter()
                .filter(|u| u.role == Role::GroupAdmin && u.active)
                .map(|u| RecoveryAdmin {
                    login: u.login,
                    display_name: u.display_name,
                })
                .collect::<Vec<_>>()
        });
        let journaled = match &listed {
            Ok(admins) => self.audit(
                now_ms,
                "RECOVERY_ADMINS_LISTED",
                "project",
                "#recovery",
                None::<&()>,
                Some(&admins.len()),
            ),
            Err(_) => Ok(()),
        };
        self.repo.lock();
        journaled?;
        self.throttle.succeed("#recovery");
        listed
    }

    /// Unwraps the master key with the recovery key, with the same growing
    /// delay as the passwords after a wrong key.
    fn recovery_master_key(&mut self, recovery_key: &str, now_ms: i64) -> ServiceResult<SecretKey> {
        let wait = self.throttle.retry_after("#recovery", now_ms);
        if wait > 0 {
            return Err(AppError::new(
                "THROTTLED",
                "errors.throttled",
                Some(wait.to_string()),
            ));
        }
        let envelope = self
            .repo
            .envelopes()
            .into_iter()
            .find(|e| e.kind == EnvelopeKind::Recovery);
        let normalized = crypto::normalize_recovery_key(recovery_key);
        match envelope.map(|e| crypto::unwrap(&e, normalized.as_bytes())) {
            Some(Ok(key)) => Ok(key),
            _ => Err(self.failed("#recovery", now_ms)),
        }
    }

    fn failed(&mut self, login: &str, now_ms: i64) -> AppError {
        let delay = self.throttle.fail(login, now_ms);
        AppError::new("AUTH_FAILED", "errors.authFailed", Some(delay.to_string()))
    }

    fn find_user(&self, login: &str) -> ServiceResult<User> {
        self.repo
            .users()
            .map_err(store)?
            .into_iter()
            .find(|u| u.login.eq_ignore_ascii_case(login))
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))
    }

    fn open_session(
        &mut self,
        login: &str,
        key: SecretKey,
        now_ms: i64,
        action: &str,
    ) -> ServiceResult<SessionInfo> {
        if !self.repo.is_unlocked() {
            self.repo.unlock(&key).map_err(store)?;
        }
        let user = match self.find_user(login) {
            Ok(u) if u.active => u,
            Ok(_) => {
                self.repo.lock();
                return Err(err("AUTH_FAILED", "errors.accountDisabled"));
            }
            Err(e) => {
                self.repo.lock();
                return Err(e);
            }
        };
        if let Ok(Some(meta)) = self.repo.meta() {
            self.idle_ms = i64::from(meta.idle_minutes.max(1)) * 60_000;
        }
        self.throttle.succeed(login);
        let session_info = info(&user);
        self.session = Some(Session {
            user: user.clone(),
            key,
        });
        self.last_activity = now_ms;
        self.audit(now_ms, action, "user", &user.login, None::<&()>, None::<&()>)?;
        if let Some(from) = self.repo.take_migration() {
            let to = SCHEMA_VERSION;
            self.audit(
                now_ms,
                "FILE_CONVERTED",
                "project",
                "schema",
                Some(&from),
                Some(&to),
            )?;
        }
        // Performance audit (v0.9.3): the facts are read once, when the
        // project opens, rather than by the first page (1 million facts:
        // about 2 s, which made that page slower than the 2 s budget). A
        // failure here is reported by the page that needs the data.
        let _ = self.dataset();
        Ok(session_info)
    }

    /// Locks the project: the key is wiped, the password is required again.
    pub fn lock(&mut self, now_ms: i64) {
        if let Some(login) = self.session.as_ref().map(|s| s.user.login.clone()) {
            let _ = self.audit(now_ms, "LOCK", "user", &login, None::<&()>, None::<&()>);
        }
        self.session = None; // `SecretKey` is zeroized on drop
        self.staged = None;
        self.cache.clear();
        self.repo.lock();
    }

    /// Checks the session and the inactivity timeout; refreshes activity.
    fn guard(&mut self, now_ms: i64, allow_pending_password: bool) -> ServiceResult<User> {
        let Some(session) = &self.session else {
            return Err(err("LOCKED", "errors.locked"));
        };
        if now_ms - self.last_activity > self.idle_ms {
            self.lock(now_ms);
            return Err(err("LOCKED", "errors.idleLocked"));
        }
        if session.user.must_change_password && !allow_pending_password {
            return Err(err("MUST_CHANGE_PASSWORD", "errors.mustChangePassword"));
        }
        self.last_activity = now_ms;
        Ok(session.user.clone())
    }

    fn require(&mut self, now_ms: i64, permission: Permission, target: Target<'_>) -> ServiceResult<User> {
        let user = self.guard(now_ms, false)?;
        if allowed(user.role, &user.scope, permission, target) {
            Ok(user)
        } else {
            let _ = self.audit(
                now_ms,
                "DENIED",
                "permission",
                &format!("{permission:?}"),
                None::<&()>,
                None::<&()>,
            );
            Err(forbidden())
        }
    }

    /// Keeps the session alive (user activity in the interface).
    pub fn touch(&mut self, now_ms: i64) -> ServiceResult<()> {
        self.guard(now_ms, true).map(|_| ())
    }

    fn audit<B: Serialize, A: Serialize>(
        &mut self,
        now_ms: i64,
        action: &str,
        object_type: &str,
        object_id: &str,
        before: Option<&B>,
        after: Option<&A>,
    ) -> ServiceResult<()> {
        let user = self
            .session
            .as_ref()
            .map(|s| s.user.login.clone())
            .unwrap_or_default();
        let last = self.repo.audit_last().map_err(store)?;
        let entry = audit::next_entry(
            last.as_ref(),
            iso8601(now_ms),
            &user,
            action,
            object_type,
            object_id,
            before.and_then(json),
            after.and_then(json),
        );
        // Every write is journalled: drop the consolidation cache here.
        // An export or a share writes no figure: the cache stays.
        if !action.starts_with("DENIED") && action != "EXPORT" && !action.starts_with("SHARE_") {
            self.cache.clear();
        }
        self.repo.append_audit(&entry).map_err(store)
    }

    fn key(&self) -> ServiceResult<&SecretKey> {
        self.session
            .as_ref()
            .map(|s| &s.key)
            .ok_or_else(|| err("LOCKED", "errors.locked"))
    }

    pub fn change_password(
        &mut self,
        current: &str,
        new_password: &str,
        now_ms: i64,
    ) -> ServiceResult<SessionInfo> {
        let mut user = self.guard(now_ms, true)?;
        let own = self
            .repo
            .envelopes()
            .into_iter()
            .find(|e| e.kind == EnvelopeKind::Password && e.owner == user.login)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        if crypto::unwrap(&own, current.as_bytes()).is_err() {
            return Err(self.failed(&user.login.clone(), now_ms));
        }
        check_password(new_password)?;
        if current == new_password {
            return Err(err("WEAK_PASSWORD", "errors.samePassword"));
        }
        let envelope = crypto::wrap(
            self.key()?,
            new_password.as_bytes(),
            EnvelopeKind::Password,
            &user.login,
            self.kdf,
        )
        .map_err(|_| err("CRYPTO", "errors.crypto"))?;
        self.repo.put_envelope(envelope).map_err(store)?;
        if user.must_change_password {
            user.must_change_password = false;
            self.repo.upsert_user(&user).map_err(store)?;
            if let Some(s) = self.session.as_mut() {
                s.user = user.clone();
            }
        }
        self.audit(
            now_ms,
            "PASSWORD_CHANGE",
            "user",
            &user.login,
            None::<&()>,
            None::<&()>,
        )?;
        Ok(info(&user))
    }

    // ----- Users (ManageUsers) ------------------------------------------------

    pub fn list_users(&mut self, now_ms: i64) -> ServiceResult<Vec<User>> {
        self.require(now_ms, Permission::ManageUsers, Target::Global)?;
        self.repo.users().map_err(store)
    }

    pub fn create_user(&mut self, n: NewUser, now_ms: i64) -> ServiceResult<User> {
        self.require(now_ms, Permission::ManageUsers, Target::Global)?;
        let login = n.login.trim().to_lowercase();
        if !valid_login(&login) || !valid_display_name(&n.display_name) {
            return Err(AppError::invalid_input("login or display name"));
        }
        validate_scope(n.role, &n.scope).map_err(|k| err("INVALID_INPUT", k))?;
        self.check_scope_codes(&n.scope)?;
        if self.find_user(&login).is_ok() {
            return Err(err("CONFLICT", "errors.loginTaken"));
        }
        check_password(&n.temporary_password)?;
        let envelope = crypto::wrap(
            self.key()?,
            n.temporary_password.as_bytes(),
            EnvelopeKind::Password,
            &login,
            self.kdf,
        )
        .map_err(|_| err("CRYPTO", "errors.crypto"))?;
        let user = User {
            login,
            display_name: n.display_name.trim().to_owned(),
            role: n.role,
            scope: if n.scope.all { Scope::all() } else { n.scope },
            active: true,
            must_change_password: true,
            created_at: iso8601(now_ms),
        };
        self.repo.put_envelope(envelope).map_err(store)?;
        self.repo.upsert_user(&user).map_err(store)?;
        self.audit(
            now_ms,
            "USER_CREATE",
            "user",
            &user.login,
            None::<&()>,
            Some(&user),
        )?;
        Ok(user)
    }

    pub fn update_user(&mut self, u: UserUpdate, now_ms: i64) -> ServiceResult<User> {
        let me = self.require(now_ms, Permission::ManageUsers, Target::Global)?;
        let before = self.find_user(&u.login)?;
        if !valid_display_name(&u.display_name) {
            return Err(AppError::invalid_input("display name"));
        }
        validate_scope(u.role, &u.scope).map_err(|k| err("INVALID_INPUT", k))?;
        self.check_scope_codes(&u.scope)?;
        let admins = self.repo.users().map_err(store)?;
        let other_admin = admins
            .iter()
            .any(|x| x.active && x.role == Role::GroupAdmin && !x.login.eq_ignore_ascii_case(&before.login));
        if before.role == Role::GroupAdmin && (u.role != Role::GroupAdmin || !u.active) && !other_admin {
            return Err(err("CONFLICT", "errors.lastAdmin"));
        }
        if before.login == me.login && !u.active {
            return Err(err("CONFLICT", "errors.selfDisable"));
        }
        let after = User {
            display_name: u.display_name.trim().to_owned(),
            role: u.role,
            scope: if u.scope.all { Scope::all() } else { u.scope },
            active: u.active,
            ..before.clone()
        };
        self.repo.upsert_user(&after).map_err(store)?;
        if !after.active {
            // A disabled account loses its envelope: it can no longer unlock.
            self.repo
                .remove_envelope(EnvelopeKind::Password, &after.login)
                .map_err(store)?;
        }
        self.audit(
            now_ms,
            "USER_UPDATE",
            "user",
            &after.login,
            Some(&before),
            Some(&after),
        )?;
        Ok(after)
    }

    /// New temporary password (new envelope), to change at next login.
    pub fn reset_password(&mut self, login: &str, temporary: &str, now_ms: i64) -> ServiceResult<User> {
        self.require(now_ms, Permission::ManageUsers, Target::Global)?;
        let mut user = self.find_user(login)?;
        check_password(temporary)?;
        let envelope = crypto::wrap(
            self.key()?,
            temporary.as_bytes(),
            EnvelopeKind::Password,
            &user.login,
            self.kdf,
        )
        .map_err(|_| err("CRYPTO", "errors.crypto"))?;
        self.repo.put_envelope(envelope).map_err(store)?;
        user.must_change_password = true;
        user.active = true;
        self.repo.upsert_user(&user).map_err(store)?;
        self.audit(
            now_ms,
            "PASSWORD_RESET",
            "user",
            &user.login,
            None::<&()>,
            None::<&()>,
        )?;
        Ok(user)
    }

    fn check_scope_codes(&self, scope: &Scope) -> ServiceResult<()> {
        let entities = self.repo.entities().map_err(store)?;
        let bus = self.repo.business_units().map_err(store)?;
        let ok = scope
            .entities
            .iter()
            .all(|c| entities.iter().any(|e| &e.code == c))
            && scope.bus.iter().all(|c| bus.iter().any(|b| &b.code == c));
        if ok {
            Ok(())
        } else {
            Err(err("INVALID_INPUT", "errors.unknownScope"))
        }
    }

    // ----- Audit (ViewAudit) ----------------------------------------------------

    pub fn audit_page(&mut self, offset: u32, limit: u32, now_ms: i64) -> ServiceResult<AuditPage> {
        self.require(now_ms, Permission::ViewAudit, Target::Global)?;
        Ok(AuditPage {
            entries: self.repo.audit_entries(offset, limit.min(500)).map_err(store)?,
            total: self.repo.audit_count().map_err(store)?,
        })
    }

    pub fn audit_verify(&mut self, now_ms: i64) -> ServiceResult<AuditCheck> {
        self.require(now_ms, Permission::ViewAudit, Target::Global)?;
        Ok(audit::verify(&self.repo.audit_all().map_err(store)?))
    }

    // ----- Structure ------------------------------------------------------------

    /// Entities and BUs visible to the user (scope applied in Rust, §6.3).
    pub fn structure(&mut self, now_ms: i64) -> ServiceResult<StructureView> {
        let user = self.guard(now_ms, false)?;
        let entities = self.repo.entities().map_err(store)?;
        let bus = self.repo.business_units().map_err(store)?;
        let see_all = access(user.role, Permission::ViewDashboards) == Access::All;
        let visible = |e: &Entity, b: &BusinessUnit| see_all || user.scope.covers_bu(&e.code, &b.code);
        let nodes = entities
            .into_iter()
            .filter_map(|e| {
                let own: Vec<BusinessUnit> = bus
                    .iter()
                    .filter(|b| b.entity == e.code && visible(&e, b))
                    .cloned()
                    .collect();
                let shown = see_all || user.scope.covers_entity(&e.code) || !own.is_empty();
                shown.then_some(EntityNode { entity: e, bus: own })
            })
            .collect();
        let holding_name = self
            .repo
            .meta()
            .map_err(store)?
            .map(|m| m.holding_name)
            .unwrap_or_default();
        Ok(StructureView {
            holding_name,
            entities: nodes,
            can_edit: allowed(
                user.role,
                &user.scope,
                Permission::ManageStructure,
                Target::Global,
            ),
        })
    }

    pub fn save_entity(&mut self, entity: Entity, now_ms: i64) -> ServiceResult<Entity> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        entity.validate().map_err(|k| err("INVALID_INPUT", k))?;
        let before = self
            .repo
            .entities()
            .map_err(store)?
            .into_iter()
            .find(|e| e.code == entity.code);
        self.repo.upsert_entity(&entity).map_err(store)?;
        let action = if before.is_some() {
            "ENTITY_UPDATE"
        } else {
            "ENTITY_CREATE"
        };
        self.audit(
            now_ms,
            action,
            "entity",
            &entity.code,
            before.as_ref(),
            Some(&entity),
        )?;
        Ok(entity)
    }

    pub fn save_business_unit(&mut self, bu: BusinessUnit, now_ms: i64) -> ServiceResult<BusinessUnit> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        bu.validate().map_err(|k| err("INVALID_INPUT", k))?;
        if !self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .any(|e| e.code == bu.entity)
        {
            return Err(err("INVALID_INPUT", "errors.unknownEntity"));
        }
        let before = self
            .repo
            .business_units()
            .map_err(store)?
            .into_iter()
            .find(|b| b.code == bu.code);
        if let Some(b) = &before {
            if b.entity != bu.entity {
                return Err(err("INVALID_INPUT", "errors.buEntityChange"));
            }
        }
        self.repo.upsert_business_unit(&bu).map_err(store)?;
        let action = if before.is_some() {
            "BU_UPDATE"
        } else {
            "BU_CREATE"
        };
        self.audit(now_ms, action, "bu", &bu.code, before.as_ref(), Some(&bu))?;
        Ok(bu)
    }

    /// Writes since the last backup (EX-B01).
    pub fn take_dirty(&mut self) -> u64 {
        self.repo.take_dirty()
    }

    /// Writes since the last backup, read without resetting the counter
    /// nor counting as user activity (save indicator).
    pub fn pending_changes(&self) -> u64 {
        self.repo.pending_changes()
    }

    pub fn is_open(&self) -> bool {
        self.session.is_some()
    }

    /// Records a backup or a restore in the journal.
    pub fn record(&mut self, now_ms: i64, action: &str, object_id: &str) -> ServiceResult<()> {
        if self.session.is_some() && self.repo.is_unlocked() {
            self.audit(now_ms, action, "backup", object_id, None::<&()>, None::<&()>)
        } else {
            Ok(())
        }
    }

    /// Permission check for host-side features (backups, exports…).
    pub fn authorize(&mut self, permission: Permission, now_ms: i64) -> ServiceResult<SessionInfo> {
        let user = self.require(now_ms, permission, Target::Global)?;
        Ok(info(&user))
    }
}

mod analytic_ops;
mod assets_ops;
mod balance_ops;
mod billing_ops;
mod comment_ops;
mod consolidation_ops;
mod controls_ops;
mod dashboard_cgnc_ops;
mod dashboard_ops;
mod export_ops;
mod global_budget_ops;
mod ifrs_dividends_ops;
mod ifrs_impairment_ops;
mod ifrs_ops;
mod ifrs_registers;
mod ifrs_statements_ops;
mod import_ops;
mod investment_ops;
mod kpi_file_ops;
mod pedagogy_bridge_ops;
mod pedagogy_edit_ops;
mod pedagogy_ops;
mod receivables_follow;
mod receivables_ops;
mod receivables_view;
mod settings_ops;
mod share_ops;
mod share_tunnel_ops;
mod statements_ops;
mod statutory_ops;
mod table_ops;
mod treasury_ops;
mod treasury_plan_ops;
mod views_ops;
mod workflow_ops;

pub use analytic_ops::{
    AnalyticAmounts, AnalyticOption, AnalyticRequest, AnalyticRow, AnalyticRulesSaveRequest, AnalyticView,
    ANALYTIC_SHEET,
};
pub use assets_ops::{
    AssetEntity, AssetPlanRequest, AssetPlanView, AssetRow, AssetRubric, AssetSaveRequest, AssetsRequest,
    AssetsView, DotationCheck,
};
pub use balance_ops::{
    BalanceDrillRequest, BalanceEntity, BalanceRequest, BalanceRow, BalanceSource, BalanceView,
    BalanceWarning,
};
pub use billing_ops::{
    BillingKey, BillingRequest, BillingView, CustomerRow, CustomerSaveRequest, DocumentRow,
    DocumentSaveRequest, PaymentRow, PaymentSaveRequest,
};
pub use controls_ops::{ControlCheck, ControlsReport, ImportAnomaly};
pub use dashboard_cgnc_ops::{CgncContribution, CgncDashboardView, CgncFigure, CgncIndicator, CgncStep};
pub use dashboard_ops::DashboardTitle;
pub use export_ops::{ExportContext, ExportFormat, ExportPage, ExportRequest};
pub use global_budget_ops::{
    GlobalBudgetRequest, GlobalBudgetRow, GlobalBudgetSaveRequest, GlobalBudgetView, BUDGET_KINDS,
    GLOBAL_BUDGET_SHEET,
};
pub use ifrs_dividends_ops::{IfrsDividend, IfrsDividendEntity, IfrsDividendRequest};
pub use ifrs_ops::{
    IfrsAction, IfrsDecideRequest, IfrsItem, IfrsStatus, IfrsTotals, IfrsView, LeaseRow, StaffCount,
};
pub use ifrs_registers::{EmployeeSaveRequest, LeaseSaveRequest, RegisterKey};
pub use ifrs_statements_ops::{
    IfrsCounts, IfrsEquityRow, IfrsLine, IfrsStatementsRequest, IfrsStatementsView,
};
pub use import_ops::{
    BatchDetail, CommitRequest, ProfileMatch, SaveProfileRequest, StageRequest, StageResult, POSITIONS_KIND,
};
pub use investment_ops::{
    InvestmentDotation, InvestmentKey, InvestmentRow, InvestmentSaveRequest, InvestmentsRequest,
    InvestmentsView, INVESTMENT_SHEET,
};
pub use pedagogy_bridge_ops::{GatewayRequest, GatewaySaveRequest, GatewayTarget, GatewayView};
pub use pedagogy_edit_ops::{
    PedagogyCreateRequest, PedagogyModelView, PedagogySwitchRequest, PedagogyUpdateRequest,
};
pub use pedagogy_ops::{
    CohortOption, NomOverview, PedagogyCompareRequest, PedagogyExport, PedagogyImportRequest,
    PedagogyImportResult, PedagogyOverview, PedagogyRecord, PedagogySource, StatOverview,
};
pub use receivables_follow::{
    DunningAction, DunningRow, DunningSaveRequest, ProvisionCustomer, ProvisionEntity, ProvisionGridRequest,
    ProvisionRuleRequest, ProvisionView,
};
pub use receivables_ops::{ReceivableSourceKind, ReceivablesDeleteRequest};
pub use receivables_view::{
    ReceivableAmounts, ReceivableCustomer, ReceivableEntity, ReceivablePoint, ReceivableSource,
    ReceivablesRequest, ReceivablesView,
};
pub use settings_ops::{ImportReport, SettingsView};
pub use share_ops::{
    ShareAccess, ShareAccessOutcome, ShareChannel, ShareFileRequest, ShareFileResult, ShareLanLink,
    ShareLanRequest, ShareLanSecrets, ShareNetwork, ShareRecord, ShareStartRequest, ShareStatus, ShareView,
};
pub use share_tunnel_ops::{ShareSettings, ShareTunnelRequest, MAX_TUNNEL_MS};
pub use statements_ops::{
    CgncStatement, StatementLine, StatementsDrillRequest, StatementsRequest, StatementsView,
};
pub use statutory_ops::{ParticipationKey, ParticipationSaveRequest, StatutoryView};
pub use table_ops::TableResult;
pub use treasury_ops::{
    TreasuryAmount, TreasuryDrillRequest, TreasuryEntity, TreasuryIndicator, TreasuryPoint, TreasuryRequest,
    TreasuryUnit, TreasuryVatRequest, TreasuryView,
};
pub use treasury_plan_ops::{
    DelayMode, DelaySetting, PlanColumn, PlanEntity, PlanFlow, PlanHorizon, PlanLine, TreasuryDelayRequest,
    TreasuryFlowsRequest, TreasuryPlanRequest, TreasuryPlanView,
};
pub use views_ops::{SaveViewRequest, SavedView};
