//! Registers of the IFRS restatements (v1.9.1): lease contracts (catalog
//! `ifrs_lease`, key `entity|code`), staff census (catalog `ifrs_employee`,
//! same key, visible to the roles that may see salaries) and settings
//! (catalog `ifrs_settings`).

use serde::{Deserialize, Serialize};

use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::ifrs::{self, Employee, Lease, Settings};
use crate::security::permissions::{Permission, Target};

pub(super) const LEASES: &str = "ifrs_lease";
pub(super) const EMPLOYEES: &str = "ifrs_employee";
const SETTINGS: &str = "ifrs_settings";
const SETTINGS_KEY: &str = "settings";
const MAX_LABEL: usize = 80;

pub(super) fn key(entity: &str, code: &str) -> String {
    format!("{entity}|{code}")
}

/// Contract or employee of a register (entity, code).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RegisterKey {
    pub entity: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LeaseSaveRequest {
    /// Contract replaced, when edited; `None`: a new one.
    pub previous: Option<RegisterKey>,
    pub lease: Lease,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct EmployeeSaveRequest {
    pub previous: Option<RegisterKey>,
    pub employee: Employee,
}

/// What the journal keeps of an employee: no date nor salary.
#[derive(Serialize)]
struct Trace<'a> {
    entity: &'a str,
    code: &'a str,
}

fn normalise(entity: &mut String, code: &mut String) {
    *entity = entity.trim().to_ascii_uppercase();
    *code = code.trim().to_owned();
}

impl ProjectService {
    fn list<T: serde::de::DeserializeOwned>(&self, catalog: &str) -> ServiceResult<Vec<T>> {
        Ok(self
            .repo
            .catalog(catalog)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<T>(j).ok())
            .collect())
    }

    pub(crate) fn leases(&self) -> ServiceResult<Vec<Lease>> {
        let mut out: Vec<Lease> = self.list(LEASES)?;
        out.sort_by(|a, b| (&a.entity, &a.code).cmp(&(&b.entity, &b.code)));
        Ok(out)
    }

    pub(crate) fn employees(&self) -> ServiceResult<Vec<Employee>> {
        let mut out: Vec<Employee> = self.list(EMPLOYEES)?;
        out.sort_by(|a, b| (&a.entity, &a.code).cmp(&(&b.entity, &b.code)));
        Ok(out)
    }

    pub(crate) fn ifrs_settings(&self) -> ServiceResult<Settings> {
        Ok(self
            .repo
            .catalog(SETTINGS)
            .map_err(store)?
            .iter()
            .find_map(|j| serde_json::from_str::<Settings>(j).ok())
            .unwrap_or_default())
    }

    /// `L|entity|code` and `E|entity|code` of the registers (import).
    pub(crate) fn ifrs_keys(&self) -> ServiceResult<std::collections::HashSet<String>> {
        let mut out: std::collections::HashSet<String> = self
            .leases()?
            .into_iter()
            .map(|l| format!("L|{}|{}", l.entity, l.code))
            .collect();
        out.extend(
            self.employees()?
                .into_iter()
                .map(|e| format!("E|{}|{}", e.entity, e.code)),
        );
        Ok(out)
    }

    fn known_entity(&self, code: &str) -> ServiceResult<()> {
        if self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .any(|e| e.code == code)
        {
            Ok(())
        } else {
            Err(err("INVALID_INPUT", "ifrs.errors.unknownEntity"))
        }
    }

    /// Stores the settings, already checked (demo).
    pub(crate) fn put_ifrs_settings(&mut self, s: &Settings) -> ServiceResult<()> {
        let json = serde_json::to_string(s).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(SETTINGS, SETTINGS_KEY, 0, &json)
            .map_err(store)
    }

    /// Stores a contract (import or screen), already checked.
    pub(crate) fn put_lease(&mut self, l: &Lease) -> ServiceResult<()> {
        let json = serde_json::to_string(l).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(LEASES, &key(&l.entity, &l.code), 0, &json)
            .map_err(store)
    }

    pub(crate) fn put_employee(&mut self, e: &Employee) -> ServiceResult<()> {
        let json = serde_json::to_string(e).map_err(|x| err_internal(&x))?;
        self.repo
            .put_catalog(EMPLOYEES, &key(&e.entity, &e.code), 0, &json)
            .map_err(store)
    }

    pub fn lease_save(&mut self, req: LeaseSaveRequest, now_ms: i64) -> ServiceResult<()> {
        let mut lease = req.lease;
        normalise(&mut lease.entity, &mut lease.code);
        lease.label = lease.label.trim().chars().take(MAX_LABEL).collect();
        self.require(now_ms, Permission::EditData, Target::Entity(&lease.entity))?;
        if let Some(p) = &req.previous {
            self.require(now_ms, Permission::EditData, Target::Entity(&p.entity))?;
        }
        self.known_entity(&lease.entity)?;
        ifrs::validate_lease(&lease).map_err(|e| err("INVALID_INPUT", e.key()))?;
        let all = self.leases()?;
        let find = |e: &str, c: &str| all.iter().find(|l| l.entity == e && l.code == c).cloned();
        let previous = req.previous.as_ref().and_then(|k| find(&k.entity, &k.code));
        let same = find(&lease.entity, &lease.code);
        let moved = previous
            .as_ref()
            .is_none_or(|p| p.entity != lease.entity || p.code != lease.code);
        if same.is_some() && moved {
            return Err(err("INVALID_INPUT", "ifrs.errors.duplicate"));
        }
        if let Some(p) = &previous {
            self.repo
                .delete_catalog(LEASES, &key(&p.entity, &p.code))
                .map_err(store)?;
        }
        self.put_lease(&lease)?;
        self.audit(
            now_ms,
            "IFRS_LEASE_SAVE",
            LEASES,
            &key(&lease.entity, &lease.code),
            previous.as_ref(),
            Some(&lease),
        )
    }

    pub fn lease_delete(&mut self, req: RegisterKey, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let k = key(&req.entity, &req.code);
        let before = self
            .leases()?
            .into_iter()
            .find(|l| l.entity == req.entity && l.code == req.code)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        self.repo.delete_catalog(LEASES, &k).map_err(store)?;
        self.audit(
            now_ms,
            "IFRS_LEASE_DELETE",
            LEASES,
            &k,
            Some(&before),
            None::<&Lease>,
        )
    }

    pub fn employee_save(&mut self, req: EmployeeSaveRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let mut e = req.employee;
        normalise(&mut e.entity, &mut e.code);
        self.known_entity(&e.entity)?;
        ifrs::validate_employee(&e).map_err(|x| err("INVALID_INPUT", x.key()))?;
        let all = self.employees()?;
        let exists = |en: &str, c: &str| all.iter().any(|x| x.entity == en && x.code == c);
        let moved = req
            .previous
            .as_ref()
            .is_none_or(|p| p.entity != e.entity || p.code != e.code);
        if moved && exists(&e.entity, &e.code) {
            return Err(err("INVALID_INPUT", "ifrs.errors.duplicate"));
        }
        let before = req.previous.as_ref().filter(|p| exists(&p.entity, &p.code));
        if let Some(p) = before {
            self.repo
                .delete_catalog(EMPLOYEES, &key(&p.entity, &p.code))
                .map_err(store)?;
        }
        self.put_employee(&e)?;
        let trace_before = before.map(|p| Trace {
            entity: &p.entity,
            code: &p.code,
        });
        let k = key(&e.entity, &e.code);
        let after = Trace {
            entity: &e.entity,
            code: &e.code,
        };
        self.audit(
            now_ms,
            "IFRS_EMPLOYEE_SAVE",
            EMPLOYEES,
            &k,
            trace_before.as_ref(),
            Some(&after),
        )
    }

    pub fn employee_delete(&mut self, req: RegisterKey, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let k = key(&req.entity, &req.code);
        if !self
            .employees()?
            .iter()
            .any(|e| e.entity == req.entity && e.code == req.code)
        {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        self.repo.delete_catalog(EMPLOYEES, &k).map_err(store)?;
        let before = Trace {
            entity: &req.entity,
            code: &req.code,
        };
        self.audit(
            now_ms,
            "IFRS_EMPLOYEE_DELETE",
            EMPLOYEES,
            &k,
            Some(&before),
            None::<&Trace>,
        )
    }

    pub fn ifrs_settings_save(&mut self, mut s: Settings, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let codes: Vec<String> = self
            .repo
            .entities()
            .map_err(store)?
            .into_iter()
            .map(|e| e.code)
            .collect();
        s.entity_tax_bps.retain(|e, _| codes.contains(e));
        s.entity_hypotheses.retain(|e, _| codes.contains(e));
        s.impairment.retain(|e, _| codes.contains(e));
        ifrs::validate_settings(&s).map_err(|e| err("INVALID_INPUT", e.key()))?;
        let before = self.ifrs_settings()?;
        let json = serde_json::to_string(&s).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(SETTINGS, SETTINGS_KEY, 0, &json)
            .map_err(store)?;
        self.audit(
            now_ms,
            "IFRS_SETTINGS",
            SETTINGS,
            SETTINGS_KEY,
            Some(&before),
            Some(&s),
        )
    }
}
