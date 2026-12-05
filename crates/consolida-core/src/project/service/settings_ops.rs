//! Reference data operations (PRD §3): read by every signed-in user,
//! written by the roles that may manage the structure, every write
//! validated by the core and journaled.

use serde::{Deserialize, Serialize};

use super::{err, store, ProjectService, ServiceResult, Target};
use crate::project::model::ProjectMeta;
use crate::project::settings::mapping::{self, MappingPreview};
use crate::project::settings::templates::{self, ChartTemplate};
use crate::project::settings::{
    parse_rates, Context, HoldingSettings, LineError, ProjectSettings, SettingKind, SettingRecord,
};
use crate::security::permissions::{access, Access, Permission};

/// Catalog key of the holding logo (kept apart: it can weigh 400 KB).
const LOGO: (&str, &str) = ("holding", "logo");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SettingsView {
    pub settings: ProjectSettings,
    pub holding: HoldingSettings,
    pub can_edit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ImportReport {
    pub imported: u32,
    pub skipped: u32,
    pub errors: Vec<LineError>,
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The logo is replaced by its size in the audit log.
fn redacted(h: &HoldingSettings) -> HoldingSettings {
    HoldingSettings {
        logo: h.logo.as_ref().map(|l| format!("<logo, {} octets>", l.len())),
        ..h.clone()
    }
}

impl ProjectService {
    pub(super) fn load_settings(&self) -> ServiceResult<ProjectSettings> {
        let mut settings = ProjectSettings::default();
        for kind in SettingKind::ALL {
            for json in self.repo.catalog(kind.name()).map_err(store)? {
                // Records are typed by kind: rebuild the tagged form.
                let tagged = format!(
                    "{{\"kind\":{},\"data\":{json}}}",
                    serde_json::to_string(&kind).map_err(|e| err_internal(&e))?
                );
                if let Ok(record) = serde_json::from_str::<SettingRecord>(&tagged) {
                    settings.put(record);
                }
            }
        }
        Ok(settings)
    }

    pub(super) fn holding(&self, meta: &ProjectMeta) -> ServiceResult<HoldingSettings> {
        let logo = self
            .repo
            .catalog(LOGO.0)
            .map_err(store)?
            .into_iter()
            .next()
            .and_then(|json| serde_json::from_str::<String>(&json).ok());
        Ok(HoldingSettings {
            holding_name: meta.holding_name.clone(),
            currency: meta.currency.clone(),
            accent: meta.accent.clone(),
            logo,
            idle_minutes: meta.idle_minutes,
            unmapped_policy: meta.unmapped_policy.clone(),
        })
    }

    pub(super) fn meta_required(&self) -> ServiceResult<ProjectMeta> {
        self.repo
            .meta()
            .map_err(store)?
            .ok_or_else(|| err("STORE", "errors.store"))
    }

    /// All reference data (any signed-in user may read it).
    pub fn settings(&mut self, now_ms: i64) -> ServiceResult<SettingsView> {
        let user = self.guard(now_ms, false)?;
        let meta = self.meta_required()?;
        Ok(SettingsView {
            settings: self.load_settings()?.sorted(),
            holding: self.holding(&meta)?,
            can_edit: access(user.role, Permission::ManageStructure) != Access::Denied,
        })
    }

    pub(super) fn write(&mut self, record: &SettingRecord) -> ServiceResult<()> {
        let json = match record {
            SettingRecord::Account(x) => serde_json::to_string(x),
            SettingRecord::MappingRule(x) => serde_json::to_string(x),
            SettingRecord::Rate(x) => serde_json::to_string(x),
            SettingRecord::Driver(x) => serde_json::to_string(x),
            SettingRecord::Threshold(x) => serde_json::to_string(x),
            SettingRecord::AllocationKey(x) => serde_json::to_string(x),
            SettingRecord::IcRule(x) => serde_json::to_string(x),
            SettingRecord::Axis(x) => serde_json::to_string(x),
            SettingRecord::Group(x) => serde_json::to_string(x),
            SettingRecord::Version(x) => serde_json::to_string(x),
            SettingRecord::KpiGroup(x) => serde_json::to_string(x),
            SettingRecord::CustomKpi(x) => serde_json::to_string(x),
            SettingRecord::KpiTarget(x) => serde_json::to_string(x),
        }
        .map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(record.kind().name(), &record.key(), record.sort(), &json)
            .map_err(store)
    }

    /// Validates, normalises, stores and journals one record.
    pub fn save_setting(&mut self, record: SettingRecord, now_ms: i64) -> ServiceResult<SettingRecord> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let settings = self.load_settings()?;
        let entities = self.repo.entities().map_err(store)?;
        let bus = self.repo.business_units().map_err(store)?;
        let ctx = Context {
            entities: &entities,
            bus: &bus,
            settings: &settings,
        };
        let record = match record {
            SettingRecord::Account(mut a) => {
                a.code = a.code.trim().to_owned();
                a.level = ctx.account_level(a.parent.as_deref());
                SettingRecord::Account(a)
            }
            SettingRecord::MappingRule(mut r) if r.id.is_empty() => {
                let next = settings
                    .mapping_rules
                    .iter()
                    .filter(|x| x.entity == r.entity)
                    .filter_map(|x| x.id.rsplit('-').next()?.parse::<u32>().ok())
                    .max()
                    .unwrap_or(0)
                    + 1;
                r.id = format!("{}-{next:03}", r.entity);
                SettingRecord::MappingRule(r)
            }
            // The lock and the statuses change through the workflow only;
            // a locked version is immutable (CLAUDE.md §6.9).
            SettingRecord::Version(mut v) => {
                v.code = v.code.trim().to_uppercase();
                let current = settings.versions.iter().find(|x| x.code == v.code);
                if current.is_some_and(|x| x.locked) {
                    let _ = self.audit(
                        now_ms,
                        "DENIED_LOCKED",
                        "version",
                        &v.code,
                        None::<&()>,
                        None::<&()>,
                    );
                    return Err(err("INVALID_INPUT", "workflow.errors.locked"));
                }
                v.locked = false;
                v.statuses = current.map(|x| x.statuses.clone()).unwrap_or_default();
                SettingRecord::Version(v)
            }
            other => other,
        };
        ctx.validate(&record).map_err(|k| err("INVALID_INPUT", k))?;
        let before = find(&settings, record.kind(), &record.key());
        self.write(&record)?;
        let action = if before.is_some() {
            "SETTING_UPDATE"
        } else {
            "SETTING_CREATE"
        };
        let (kind, key) = (record.kind().name(), record.key());
        self.audit(now_ms, action, kind, &key, before.as_ref(), Some(&record))?;
        Ok(record)
    }

    /// Deletes a record that nothing else uses.
    pub fn delete_setting(&mut self, kind: SettingKind, key: &str, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let settings = self.load_settings()?;
        let before = find(&settings, kind, key).ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let entities = self.repo.entities().map_err(store)?;
        let bus = self.repo.business_units().map_err(store)?;
        Context {
            entities: &entities,
            bus: &bus,
            settings: &settings,
        }
        .can_delete(kind, key)
        .map_err(|k| err("INVALID_INPUT", k))?;
        if kind == SettingKind::Version && self.version_in_use(key)? {
            return Err(err("INVALID_INPUT", "errors.inUse"));
        }
        if kind == SettingKind::Version && settings.versions.iter().any(|v| v.code == key && v.locked) {
            let _ = self.audit(now_ms, "DENIED_LOCKED", "version", key, None::<&()>, None::<&()>);
            return Err(err("INVALID_INPUT", "workflow.errors.locked"));
        }
        self.repo.delete_catalog(kind.name(), key).map_err(store)?;
        self.audit(
            now_ms,
            "SETTING_DELETE",
            kind.name(),
            key,
            Some(&before),
            None::<&()>,
        )
    }

    /// Imports a chart template: accounts not yet present are added
    /// (existing codes are kept as modified by the user).
    pub fn apply_chart_template(
        &mut self,
        template: ChartTemplate,
        now_ms: i64,
    ) -> ServiceResult<ImportReport> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let chart = templates::chart(template);
        let mut settings = self.load_settings()?;
        let offset = settings.accounts.iter().map(|a| a.sort).max().unwrap_or(0);
        let (mut imported, mut skipped) = (0, 0);
        for mut account in chart {
            if settings.accounts.iter().any(|a| a.code == account.code) {
                skipped += 1;
                continue;
            }
            account.sort += offset;
            let record = SettingRecord::Account(account);
            let ctx = Context {
                entities: &[],
                bus: &[],
                settings: &settings,
            };
            if ctx.validate(&record).is_err() {
                skipped += 1;
                continue;
            }
            self.write(&record)?;
            settings.put(record);
            imported += 1;
        }
        let name = serde_json::to_string(&template).map_err(|e| err_internal(&e))?;
        self.audit(
            now_ms,
            "CHART_TEMPLATE",
            "account",
            name.trim_matches('"'),
            None::<&()>,
            Some(&imported),
        )?;
        Ok(ImportReport {
            imported,
            skipped,
            errors: vec![],
        })
    }

    /// Imports the driver units of a sector (missing codes only).
    pub fn apply_driver_template(
        &mut self,
        sector: Option<String>,
        now_ms: i64,
    ) -> ServiceResult<ImportReport> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let settings = self.load_settings()?;
        let (mut imported, mut skipped) = (0, 0);
        for driver in templates::drivers(sector.as_deref()) {
            if settings.drivers.iter().any(|d| d.code == driver.code) {
                skipped += 1;
                continue;
            }
            self.write(&SettingRecord::Driver(driver))?;
            imported += 1;
        }
        let label = sector.unwrap_or_else(|| "ALL".to_owned());
        self.audit(
            now_ms,
            "DRIVER_TEMPLATE",
            "driver_unit",
            &label,
            None::<&()>,
            Some(&imported),
        )?;
        Ok(ImportReport {
            imported,
            skipped,
            errors: vec![],
        })
    }

    /// Applies the mapping rules of an entity to pasted test lines.
    pub fn mapping_preview(
        &mut self,
        entity: &str,
        text: &str,
        now_ms: i64,
    ) -> ServiceResult<MappingPreview> {
        self.guard(now_ms, false)?;
        let settings = self.load_settings()?;
        Ok(mapping::preview(
            &settings.mapping_rules,
            entity,
            &mapping::parse_lines(text),
        ))
    }

    /// Imports pasted exchange rates; valid lines are saved, the others
    /// reported with their line number.
    pub fn import_rates(&mut self, text: &str, now_ms: i64) -> ServiceResult<ImportReport> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let settings = self.load_settings()?;
        let (rates, errors) = parse_rates(
            text,
            &Context {
                entities: &[],
                bus: &[],
                settings: &settings,
            },
        );
        for rate in &rates {
            self.write(&SettingRecord::Rate(rate.clone()))?;
        }
        let imported = count(rates.len());
        self.audit(
            now_ms,
            "RATES_IMPORT",
            "currency_rate",
            "paste",
            None::<&()>,
            Some(&imported),
        )?;
        Ok(ImportReport {
            imported,
            skipped: count(errors.len()),
            errors,
        })
    }

    /// Holding name, currency, accent, logo and options (EX-P01).
    pub fn save_holding(&mut self, holding: HoldingSettings, now_ms: i64) -> ServiceResult<HoldingSettings> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        holding.validate().map_err(|k| err("INVALID_INPUT", k))?;
        let mut meta = self.meta_required()?;
        let before = self.holding(&meta)?;
        meta.holding_name = holding.holding_name.trim().to_owned();
        meta.currency = holding.currency.clone();
        meta.accent = holding.accent.clone();
        meta.idle_minutes = holding.idle_minutes;
        meta.unmapped_policy = holding.unmapped_policy.clone();
        self.repo.set_meta(&meta).map_err(store)?;
        match &holding.logo {
            Some(logo) => {
                let json = serde_json::to_string(logo).map_err(|e| err_internal(&e))?;
                self.repo.put_catalog(LOGO.0, LOGO.1, 0, &json).map_err(store)?;
            }
            None => self.repo.delete_catalog(LOGO.0, LOGO.1).map_err(store)?,
        }
        self.idle_ms = i64::from(meta.idle_minutes.max(1)) * 60_000;
        let after = self.holding(&meta)?;
        self.audit(
            now_ms,
            "HOLDING_UPDATE",
            "project",
            "holding",
            Some(&redacted(&before)),
            Some(&redacted(&after)),
        )?;
        Ok(after)
    }

    /// The first-setup assistant was completed or skipped (EX-F04).
    pub fn complete_setup(&mut self, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let mut meta = self.meta_required()?;
        if !meta.setup_done {
            meta.setup_done = true;
            self.repo.set_meta(&meta).map_err(store)?;
            self.audit(now_ms, "SETUP_DONE", "project", "setup", None::<&()>, None::<&()>)?;
        }
        Ok(())
    }
}

pub(super) fn err_internal(e: &serde_json::Error) -> crate::error::AppError {
    crate::error::AppError::new("INTERNAL", "errors.internal", Some(e.to_string()))
}

fn find(settings: &ProjectSettings, kind: SettingKind, key: &str) -> Option<SettingRecord> {
    let s = settings;
    let hit = |r: SettingRecord| (r.key() == key).then_some(r);
    match kind {
        SettingKind::Account => s
            .accounts
            .iter()
            .cloned()
            .map(SettingRecord::Account)
            .find_map(hit),
        SettingKind::MappingRule => s
            .mapping_rules
            .iter()
            .cloned()
            .map(SettingRecord::MappingRule)
            .find_map(hit),
        SettingKind::Rate => s.rates.iter().cloned().map(SettingRecord::Rate).find_map(hit),
        SettingKind::Driver => s.drivers.iter().cloned().map(SettingRecord::Driver).find_map(hit),
        SettingKind::Threshold => s
            .thresholds
            .iter()
            .cloned()
            .map(SettingRecord::Threshold)
            .find_map(hit),
        SettingKind::AllocationKey => s
            .allocation_keys
            .iter()
            .cloned()
            .map(SettingRecord::AllocationKey)
            .find_map(hit),
        SettingKind::IcRule => s
            .ic_rules
            .iter()
            .cloned()
            .map(SettingRecord::IcRule)
            .find_map(hit),
        SettingKind::Axis => s.axes.iter().cloned().map(SettingRecord::Axis).find_map(hit),
        SettingKind::Group => s.groups.iter().cloned().map(SettingRecord::Group).find_map(hit),
        SettingKind::Version => s
            .versions
            .iter()
            .cloned()
            .map(SettingRecord::Version)
            .find_map(hit),
        SettingKind::KpiGroup => s
            .kpi_groups
            .iter()
            .cloned()
            .map(SettingRecord::KpiGroup)
            .find_map(hit),
        SettingKind::CustomKpi => s
            .custom_kpis
            .iter()
            .cloned()
            .map(SettingRecord::CustomKpi)
            .find_map(hit),
        SettingKind::KpiTarget => s
            .kpi_targets
            .iter()
            .cloned()
            .map(SettingRecord::KpiTarget)
            .find_map(hit),
    }
}
