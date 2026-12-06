//! KPI file (PRD EX-K04): export of the custom KPIs, blank model, preview
//! and import after the user's choices.

use super::{ProjectService, ServiceResult, Target};
use crate::project::settings::kpi_file::{
    export_kpis, preview_kpi_file, read_kpi_file, KpiFile, KpiImportPreview, KpiImportReport, KpiImportStatus,
};
use crate::project::settings::{Context, SettingRecord};
use crate::security::permissions::Permission;

impl ProjectService {
    /// Custom KPIs of the project and the groups they read (journalled).
    pub fn kpi_export(&mut self, now_ms: i64) -> ServiceResult<KpiFile> {
        self.guard(now_ms, false)?;
        let file = export_kpis(&self.load_settings()?);
        let count = file.kpis.len().to_string();
        self.audit(
            now_ms,
            "KPI_EXPORT",
            "custom_kpi",
            &count,
            None::<&()>,
            None::<&()>,
        )?;
        Ok(file)
    }

    /// Each group and KPI of a file against the project; nothing is written.
    pub fn kpi_import_preview(&mut self, text: &str, now_ms: i64) -> ServiceResult<KpiImportPreview> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let settings = self.load_settings()?;
        let entities = self.repo.entities().map_err(super::store)?;
        let bus = self.repo.business_units().map_err(super::store)?;
        let ctx = Context {
            entities: &entities,
            bus: &bus,
            settings: &settings,
        };
        Ok(preview_kpi_file(&ctx, text))
    }

    /// Imports the new groups and KPIs of a file, and replaces the different
    /// ones listed in `replace` (`GROUP:CODE`, `KPI:CODE`). Groups first, so
    /// that the KPIs reading them are valid. Each record is validated and
    /// journalled like a manual save.
    pub fn kpi_import_apply(
        &mut self,
        text: &str,
        replace: &[String],
        now_ms: i64,
    ) -> ServiceResult<KpiImportReport> {
        let preview = self.kpi_import_preview(text, now_ms)?;
        if let Some(key) = preview.error {
            return Err(super::err("INVALID_INPUT", &key));
        }
        let file = read_kpi_file(text).map_err(|k| super::err("INVALID_INPUT", k))?;
        let mut report = KpiImportReport::default();
        let records = file
            .groups
            .into_iter()
            .map(SettingRecord::KpiGroup)
            .chain(file.kpis.into_iter().map(SettingRecord::CustomKpi));
        for (item, record) in preview.items.iter().zip(records) {
            let replaced = match item.status {
                KpiImportStatus::Invalid => {
                    report.invalid += 1;
                    continue;
                }
                KpiImportStatus::Same => {
                    report.kept += 1;
                    continue;
                }
                KpiImportStatus::Different if !replace.contains(&item.choice_key()) => {
                    report.kept += 1;
                    continue;
                }
                KpiImportStatus::Different => true,
                KpiImportStatus::New => false,
            };
            match self.save_setting(record, now_ms) {
                Ok(_) if replaced => report.replaced += 1,
                Ok(_) => report.added += 1,
                Err(_) => report.invalid += 1,
            }
        }
        self.audit(
            now_ms,
            "KPI_IMPORT",
            "custom_kpi",
            "file",
            None::<&()>,
            Some(&report),
        )?;
        Ok(report)
    }
}
