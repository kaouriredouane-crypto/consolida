//! Typed request/response layer shared by the Tauri shell and the WASM
//! demo backend. The `Request` enum is the allow-list of operations
//! (ARCHITECTURE §4): anything else is rejected at deserialisation.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::demo_project;
use super::model::{BusinessUnit, Entity};
use super::repository::Repository;
use super::service::{
    AnalyticRequest, AnalyticRulesSaveRequest, AssetPlanRequest, AssetSaveRequest, AssetsRequest,
    BalanceDrillRequest, BalanceRequest, BillingKey, BillingRequest, CommitRequest, CustomerSaveRequest,
    DocumentSaveRequest, DunningSaveRequest, EmployeeSaveRequest, ExportRequest, GatewayRequest,
    GatewaySaveRequest, GlobalBudgetRequest, GlobalBudgetSaveRequest, IfrsDecideRequest, IfrsDividendRequest,
    IfrsStatementsRequest, InvestmentKey, InvestmentSaveRequest, InvestmentsRequest, LeaseSaveRequest,
    NewProject, NewUser, ParticipationKey, ParticipationSaveRequest, PaymentSaveRequest,
    PedagogyCompareRequest, PedagogyCreateRequest, PedagogyImportRequest, PedagogySwitchRequest,
    PedagogyUpdateRequest, ProjectService, ProjectState, ProjectStatus, ProvisionGridRequest,
    ProvisionRuleRequest, ReceivablesDeleteRequest, ReceivablesRequest, RegisterKey, SaveProfileRequest,
    SaveViewRequest, ShareFileRequest, ShareStartRequest, ShareTunnelRequest, StageRequest,
    StatementsDrillRequest, StatementsRequest, TreasuryDelayRequest, TreasuryDrillRequest,
    TreasuryFlowsRequest, TreasuryPlanRequest, TreasuryRequest, TreasuryVatRequest, UserUpdate,
};
use super::settings::templates::ChartTemplate;
use super::settings::{kpi_file, HoldingSettings, SettingKind, SettingRecord};
use super::workflow::{DuplicateRequest, NewComment, StatusRequest};
use crate::consolidation::dashboard::{
    AxisRequest, BridgeRequest, DashboardRequest, HeatmapRequest, KpiDetailRequest, KpiPreviewRequest,
    LineReportRequest, TrendRequest, ViewRequest,
};
use crate::consolidation::{ConsolidationRequest, DrillRequest, LandingRequest, VarianceRequest};
use crate::error::AppError;
use crate::import::table::{TableConfig, TableKind};
use crate::import::ImportConfig;
use crate::pedagogy::nominal_report::NomFilter;
use crate::pedagogy::workbook::WorkbookKind;
use crate::security::crypto::KdfParams;
use crate::security::password;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "cmd", content = "args", rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Request {
    Status,
    PasswordStrength {
        password: String,
    },
    OpenDemo,
    CreateProject(NewProject),
    #[serde(rename_all = "camelCase")]
    Login {
        login: String,
        password: String,
    },
    #[serde(rename_all = "camelCase")]
    RecoveryAdmins {
        recovery_key: String,
    },
    #[serde(rename_all = "camelCase")]
    Recover {
        login: String,
        recovery_key: String,
        new_password: String,
    },
    Touch,
    Lock,
    Close,
    #[serde(rename_all = "camelCase")]
    ChangePassword {
        current: String,
        new_password: String,
    },
    ListUsers,
    CreateUser(NewUser),
    UpdateUser(UserUpdate),
    #[serde(rename_all = "camelCase")]
    ResetPassword {
        login: String,
        temporary_password: String,
    },
    AuditPage {
        offset: u32,
        limit: u32,
    },
    AuditVerify,
    Structure,
    SaveEntity(Entity),
    SaveBusinessUnit(BusinessUnit),
    Settings,
    SaveSetting(SettingRecord),
    DeleteSetting {
        kind: SettingKind,
        key: String,
    },
    ApplyChartTemplate {
        template: ChartTemplate,
    },
    ApplyDriverTemplate {
        sector: Option<String>,
    },
    MappingPreview {
        entity: String,
        text: String,
    },
    ImportRates {
        text: String,
    },
    SaveHolding(HoldingSettings),
    CompleteSetup,
    StageImport(StageRequest),
    CheckImport(ImportConfig),
    CommitImport(CommitRequest),
    DiscardImport,
    ListImports,
    ImportDetail {
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        id: i64,
    },
    CancelImport {
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        id: i64,
    },
    ListImportProfiles,
    SaveImportProfile(SaveProfileRequest),
    DeleteImportProfile {
        name: String,
    },
    AnalyzeTable {
        kind: TableKind,
    },
    CheckTable(TableConfig),
    CommitTable(TableConfig),
    /// Consolidation query (ARCHITECTURE §5.2).
    Consolidate(ConsolidationRequest),
    /// Source lines of one cell of a query.
    Drill(DrillRequest),
    /// Variances with thresholds and volume, mix and price effects.
    VarianceReport(VarianceRequest),
    /// Landing by the three methods.
    LandingReport(LandingRequest),
    /// Executive summary (EX-D01).
    SummaryReport(DashboardRequest),
    /// Income statement by intermediate balances (EX-D02).
    PnlStatement(DashboardRequest),
    /// Variance cascade (EX-D03).
    BridgeReport(BridgeRequest),
    /// Heat map of the variances (EX-D04).
    HeatmapReport(HeatmapRequest),
    /// Trends and projected landing (EX-D05).
    TrendReport(TrendRequest),
    /// Values of a transverse axis (EX-D06).
    AxisReport(AxisRequest),
    /// Controls and quality (EX-D09).
    ControlsReport(DashboardRequest),
    /// Sector indicators (EX-D07).
    KpiReport(DashboardRequest),
    /// One KPI by entity and BU.
    KpiDetail(KpiDetailRequest),
    /// Prepared web searches of a sector (EX-K04).
    KpiSearches {
        sector: String,
    },
    /// Blank KPI file and export of the custom KPIs (EX-K04).
    KpiTemplate,
    KpiExport,
    /// Preview, then import, of a KPI file.
    KpiImportPreview {
        text: String,
    },
    KpiImportApply {
        text: String,
        replace: Vec<String>,
    },
    /// Check and value of a KPI formula being written.
    KpiPreview(KpiPreviewRequest),
    /// Reporting on one account or family (EX-D12).
    LineReport(LineReportRequest),
    /// View builder (EX-D11) and its saved views.
    ViewReport(ViewRequest),
    ListViews,
    SaveView(SaveViewRequest),
    DeleteView(String),
    /// Message titles edited by the controllers.
    ListTitles,
    SetTitle {
        key: String,
        text: Option<String>,
    },
    /// Versions with their status by entity.
    VersionsOverview,
    SetEntityStatus(StatusRequest),
    PendingComments {
        version: String,
        entity: String,
    },
    LockVersion {
        code: String,
    },
    UnlockVersion {
        code: String,
        reason: String,
    },
    DuplicateVersion(DuplicateRequest),
    ListComments {
        version: Option<String>,
    },
    AddComment(NewComment),
    SetCommentResolved {
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        id: i64,
        resolved: bool,
    },
    /// Pedagogical budget (PRD §10): reports of the imported workbooks.
    PedagogyOverview(NomFilter),
    PedagogyImport(PedagogyImportRequest),
    PedagogyRemove {
        kind: WorkbookKind,
    },
    /// Excel export of a workbook (EX-PE72).
    PedagogyExport {
        kind: WorkbookKind,
    },
    /// Editors of the hypotheses (EX-PE71) and switch of a program to the
    /// nominative method (EX-PE02).
    PedagogyModel {
        kind: WorkbookKind,
    },
    PedagogyUpdate(Box<PedagogyUpdateRequest>),
    PedagogyCreate(PedagogyCreateRequest),
    PedagogySwitch(PedagogySwitchRequest),
    PedagogyCompare(PedagogyCompareRequest),
    ExportStart(ExportRequest),
    ShareStart(ShareStartRequest),
    ShareFileCreate(ShareFileRequest),
    ListShares,
    ShareRevoke {
        id: String,
    },
    ShareUnblock {
        id: String,
    },
    /// Share settings: activation of the tunnel (v0.9.2).
    ShareSettings,
    ShareSetTunnel(ShareTunnelRequest),
    /// Gateway to the full budget (EX-PE80, EX-PE81); a publication is
    /// cancelled with `CancelImport`.
    PedagogyBridge(GatewayRequest),
    PedagogyBridgeSave(GatewaySaveRequest),
    PedagogyPublish(GatewayRequest),
    /// Global budget of an entity (roadmap step 3).
    GlobalBudget(GlobalBudgetRequest),
    GlobalBudgetSave(GlobalBudgetSaveRequest),
    /// Months of lines being entered (no session needed: pure computation).
    GlobalBudgetPreview {
        items: Vec<crate::budget::PreviewItem>,
    },
    /// Analytical allocation of an entity (roadmap step 4).
    Analytic(AnalyticRequest),
    AnalyticSaveRules(AnalyticRulesSaveRequest),
    AnalyticApply(AnalyticRequest),
    /// Consolidated trial balance (v1.5.0).
    Balance(BalanceRequest),
    BalanceDrill(BalanceDrillRequest),
    /// Consolidated CGNC statements N / N-1 (v1.5.1).
    Statements(StatementsRequest),
    StatementsDrill(StatementsDrillRequest),
    Statutory(StatementsRequest),
    ParticipationSave(ParticipationSaveRequest),
    ParticipationDelete(ParticipationKey),
    Ifrs(StatementsRequest),
    IfrsStatements(IfrsStatementsRequest),
    IfrsDecide(IfrsDecideRequest),
    IfrsDividendSave(IfrsDividendRequest),
    LeaseSave(LeaseSaveRequest),
    LeaseDelete(RegisterKey),
    EmployeeSave(EmployeeSaveRequest),
    EmployeeDelete(RegisterKey),
    IfrsSettingsSave(crate::ifrs::Settings),
    DashboardCgnc(StatementsRequest),
    Treasury(TreasuryRequest),
    TreasurySetVat(TreasuryVatRequest),
    TreasuryDrill(TreasuryDrillRequest),
    TreasuryPlan(TreasuryPlanRequest),
    TreasuryPlanSetDelays(TreasuryDelayRequest),
    TreasuryPlanSaveFlows(TreasuryFlowsRequest),
    Assets(AssetsRequest),
    AssetPlan(AssetPlanRequest),
    AssetSave(AssetSaveRequest),
    AssetDelete(AssetPlanRequest),
    /// Investment budget (v1.7.1).
    Investments(InvestmentsRequest),
    InvestmentSave(InvestmentSaveRequest),
    InvestmentDelete(InvestmentKey),
    InvestmentPublish(InvestmentsRequest),
    /// Customer accounts (v1.8.0).
    Receivables(ReceivablesRequest),
    ReceivablesDelete(ReceivablesDeleteRequest),
    /// Provisions and collection follow-up (v1.8.1).
    ProvisionGridSave(ProvisionGridRequest),
    ProvisionRuleSave(ProvisionRuleRequest),
    DunningSave(DunningSaveRequest),
    /// Customer billing (v2.4.0).
    Billing(BillingRequest),
    CustomerSave(CustomerSaveRequest),
    CustomerDelete(BillingKey),
    DocumentSave(DocumentSaveRequest),
    DocumentDelete(BillingKey),
    DocumentIssue(BillingKey),
    PaymentSave(PaymentSaveRequest),
    PaymentDelete(BillingKey),
    #[serde(rename_all = "camelCase")]
    SetKeyMessage {
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        id: i64,
        key_message: bool,
    },
}

/// Host-specific services (the desktop provides files; the browser keeps
/// everything in memory).
pub trait Host {
    /// Repository for a new project (desktop: the file chosen by the user).
    fn new_repository(&mut self) -> Result<Box<dyn Repository>, AppError>;
    /// Key derivation parameters for real projects.
    fn kdf(&self) -> KdfParams {
        KdfParams::PRODUCTION
    }
    /// Called after a project is closed (desktop: forget the working copy).
    fn closed(&mut self) {}
}

#[derive(Default)]
pub struct Workspace {
    pub service: Option<ProjectService>,
}

fn to_value<T: Serialize>(value: T) -> Result<Value, AppError> {
    serde_json::to_value(value).map_err(|e| AppError::new("INTERNAL", "errors.internal", Some(e.to_string())))
}

impl Workspace {
    pub fn status(&self) -> ProjectStatus {
        match &self.service {
            Some(s) => s.status(),
            None => ProjectStatus {
                state: ProjectState::None,
                label: String::new(),
                meta: None,
                session: None,
            },
        }
    }

    pub fn service(&mut self) -> Result<&mut ProjectService, AppError> {
        self.service
            .as_mut()
            .ok_or_else(|| AppError::new("NO_PROJECT", "errors.noProject", None))
    }

    pub fn handle(&mut self, request: Request, now_ms: i64, host: &mut dyn Host) -> Result<Value, AppError> {
        match request {
            Request::Status => to_value(self.status()),
            Request::PasswordStrength { password } => to_value(password::strength(&password)),
            Request::OpenDemo => {
                self.close(now_ms, host);
                self.service = Some(demo_project::open_demo(now_ms)?);
                to_value(self.status())
            }
            Request::CreateProject(p) => {
                let repo = host.new_repository()?;
                let (service, recovery) = ProjectService::create(repo, p, host.kdf(), now_ms)?;
                self.service = Some(service);
                Ok(json!({ "status": self.status(), "recoveryKey": recovery.as_str() }))
            }
            Request::Login { login, password } => {
                self.service()?.login(&login, &password, now_ms)?;
                to_value(self.status())
            }
            Request::RecoveryAdmins { recovery_key } => {
                to_value(self.service()?.recovery_admins(&recovery_key, now_ms)?)
            }
            Request::Recover {
                login,
                recovery_key,
                new_password,
            } => {
                self.service()?
                    .recover(&login, &recovery_key, &new_password, now_ms)?;
                to_value(self.status())
            }
            Request::Touch => {
                self.service()?.touch(now_ms)?;
                to_value(self.status())
            }
            Request::Lock => {
                self.service()?.lock(now_ms);
                to_value(self.status())
            }
            Request::Close => {
                self.close(now_ms, host);
                to_value(self.status())
            }
            Request::ChangePassword {
                current,
                new_password,
            } => {
                self.service()?.change_password(&current, &new_password, now_ms)?;
                to_value(self.status())
            }
            Request::ListUsers => to_value(self.service()?.list_users(now_ms)?),
            Request::CreateUser(u) => to_value(self.service()?.create_user(u, now_ms)?),
            Request::UpdateUser(u) => to_value(self.service()?.update_user(u, now_ms)?),
            Request::ResetPassword {
                login,
                temporary_password,
            } => to_value(
                self.service()?
                    .reset_password(&login, &temporary_password, now_ms)?,
            ),
            Request::AuditPage { offset, limit } => {
                to_value(self.service()?.audit_page(offset, limit, now_ms)?)
            }
            Request::AuditVerify => to_value(self.service()?.audit_verify(now_ms)?),
            Request::Structure => to_value(self.service()?.structure(now_ms)?),
            Request::SaveEntity(e) => to_value(self.service()?.save_entity(e, now_ms)?),
            Request::SaveBusinessUnit(b) => to_value(self.service()?.save_business_unit(b, now_ms)?),
            Request::Settings => to_value(self.service()?.settings(now_ms)?),
            Request::SaveSetting(r) => to_value(self.service()?.save_setting(r, now_ms)?),
            Request::DeleteSetting { kind, key } => {
                self.service()?.delete_setting(kind, &key, now_ms)?;
                to_value(())
            }
            Request::ApplyChartTemplate { template } => {
                to_value(self.service()?.apply_chart_template(template, now_ms)?)
            }
            Request::ApplyDriverTemplate { sector } => {
                to_value(self.service()?.apply_driver_template(sector, now_ms)?)
            }
            Request::MappingPreview { entity, text } => {
                to_value(self.service()?.mapping_preview(&entity, &text, now_ms)?)
            }
            Request::ImportRates { text } => to_value(self.service()?.import_rates(&text, now_ms)?),
            Request::SaveHolding(h) => {
                let saved = self.service()?.save_holding(h, now_ms)?;
                Ok(json!({ "holding": saved, "status": self.status() }))
            }
            Request::CompleteSetup => {
                self.service()?.complete_setup(now_ms)?;
                to_value(self.status())
            }
            Request::StageImport(r) => to_value(self.service()?.stage_import(r, now_ms)?),
            Request::CheckImport(c) => to_value(self.service()?.check_import(&c, now_ms)?),
            Request::CommitImport(r) => to_value(self.service()?.commit_import(r, now_ms)?),
            Request::DiscardImport => to_value(self.service()?.discard_import(now_ms)?),
            Request::ListImports => to_value(self.service()?.list_imports(now_ms)?),
            Request::ImportDetail { id } => to_value(self.service()?.import_detail(id, now_ms)?),
            Request::CancelImport { id } => to_value(self.service()?.cancel_import(id, now_ms)?),
            Request::ListImportProfiles => to_value(self.service()?.list_import_profiles(now_ms)?),
            Request::SaveImportProfile(r) => to_value(self.service()?.save_import_profile(r, now_ms)?),
            Request::DeleteImportProfile { name } => {
                to_value(self.service()?.delete_import_profile(&name, now_ms)?)
            }
            Request::AnalyzeTable { kind } => to_value(self.service()?.analyze_table(kind, now_ms)?),
            Request::CheckTable(c) => to_value(self.service()?.check_table(&c, now_ms)?),
            Request::CommitTable(c) => to_value(self.service()?.commit_table(&c, now_ms)?),
            Request::Consolidate(r) => to_value(self.service()?.consolidate(r, now_ms)?),
            Request::Drill(r) => to_value(self.service()?.drill(r, now_ms)?),
            Request::VarianceReport(r) => to_value(self.service()?.variance_report(r, now_ms)?),
            Request::LandingReport(r) => to_value(self.service()?.landing_report(r, now_ms)?),
            Request::SummaryReport(r) => to_value(self.service()?.summary_report(r, now_ms)?),
            Request::PnlStatement(r) => to_value(self.service()?.pnl_statement(r, now_ms)?),
            Request::BridgeReport(r) => to_value(self.service()?.bridge_report(r, now_ms)?),
            Request::HeatmapReport(r) => to_value(self.service()?.heatmap_report(r, now_ms)?),
            Request::TrendReport(r) => to_value(self.service()?.trend_report(r, now_ms)?),
            Request::AxisReport(r) => to_value(self.service()?.axis_report(r, now_ms)?),
            Request::ControlsReport(r) => to_value(self.service()?.controls_report(r, now_ms)?),
            Request::KpiReport(r) => to_value(self.service()?.kpi_report(r, now_ms)?),
            Request::KpiSearches { sector } => to_value(
                kpi_file::kpi_searches(&sector)
                    .ok_or_else(|| AppError::new("INVALID_INPUT", "validation.sector", None))?,
            ),
            Request::KpiTemplate => to_value(kpi_file::kpi_template()),
            Request::KpiExport => to_value(self.service()?.kpi_export(now_ms)?),
            Request::KpiImportPreview { text } => {
                to_value(self.service()?.kpi_import_preview(&text, now_ms)?)
            }
            Request::KpiImportApply { text, replace } => {
                to_value(self.service()?.kpi_import_apply(&text, &replace, now_ms)?)
            }
            Request::KpiDetail(r) => to_value(self.service()?.kpi_detail(r, now_ms)?),
            Request::KpiPreview(r) => to_value(self.service()?.kpi_preview(r, now_ms)?),
            Request::PedagogyOverview(f) => to_value(self.service()?.pedagogy_overview(f, now_ms)?),
            Request::PedagogyImport(r) => to_value(self.service()?.pedagogy_import(r, now_ms)?),
            Request::PedagogyRemove { kind } => to_value(self.service()?.pedagogy_remove(kind, now_ms)?),
            Request::PedagogyExport { kind } => to_value(self.service()?.pedagogy_export(kind, now_ms)?),
            Request::PedagogyModel { kind } => to_value(self.service()?.pedagogy_model(kind, now_ms)?),
            Request::PedagogyUpdate(r) => to_value(self.service()?.pedagogy_update(*r, now_ms)?),
            Request::PedagogyCreate(r) => to_value(self.service()?.pedagogy_create(r, now_ms)?),
            Request::PedagogySwitch(r) => to_value(self.service()?.pedagogy_switch(r, now_ms)?),
            Request::PedagogyCompare(r) => to_value(self.service()?.pedagogy_compare(r, now_ms)?),
            Request::ExportStart(r) => to_value(self.service()?.export_start(r, now_ms)?),
            Request::ShareStart(r) => to_value(self.service()?.share_start(r, now_ms)?),
            Request::ShareFileCreate(r) => to_value(self.service()?.share_file_create(r, now_ms)?),
            Request::ListShares => to_value(self.service()?.list_shares(now_ms)?),
            Request::ShareRevoke { id } => to_value(self.service()?.share_revoke(&id, now_ms)?),
            Request::ShareUnblock { id } => to_value(self.service()?.share_unblock(&id, now_ms)?),
            Request::ShareSettings => to_value(self.service()?.share_settings(now_ms)?),
            Request::ShareSetTunnel(r) => to_value(self.service()?.share_set_tunnel(r, now_ms)?),
            Request::PedagogyBridge(r) => to_value(self.service()?.pedagogy_bridge(r, now_ms)?),
            Request::PedagogyBridgeSave(r) => to_value(self.service()?.pedagogy_bridge_save(r, now_ms)?),
            Request::PedagogyPublish(r) => to_value(self.service()?.pedagogy_publish(r, now_ms)?),
            Request::GlobalBudget(r) => to_value(self.service()?.global_budget(r, now_ms)?),
            Request::GlobalBudgetSave(r) => to_value(self.service()?.global_budget_save(r, now_ms)?),
            Request::GlobalBudgetPreview { items } => {
                to_value(items.iter().map(crate::budget::preview).collect::<Vec<_>>())
            }
            Request::Analytic(r) => to_value(self.service()?.analytic(r, now_ms)?),
            Request::AnalyticSaveRules(r) => to_value(self.service()?.analytic_save_rules(r, now_ms)?),
            Request::AnalyticApply(r) => to_value(self.service()?.analytic_apply(r, now_ms)?),
            Request::Balance(r) => to_value(self.service()?.balance(r, now_ms)?),
            Request::BalanceDrill(r) => to_value(self.service()?.balance_drill(r, now_ms)?),
            Request::Statements(r) => to_value(self.service()?.statements(r, now_ms)?),
            Request::StatementsDrill(r) => to_value(self.service()?.statements_drill(r, now_ms)?),
            Request::Statutory(r) => to_value(self.service()?.statutory(r, now_ms)?),
            Request::ParticipationSave(r) => to_value(self.service()?.participation_save(r, now_ms)?),
            Request::ParticipationDelete(r) => to_value(self.service()?.participation_delete(r, now_ms)?),
            Request::Ifrs(r) => to_value(self.service()?.ifrs(r, now_ms)?),
            Request::IfrsStatements(r) => to_value(self.service()?.ifrs_statements(r, now_ms)?),
            Request::IfrsDecide(r) => to_value(self.service()?.ifrs_decide(r, now_ms)?),
            Request::IfrsDividendSave(r) => to_value(self.service()?.ifrs_dividend_save(r, now_ms)?),
            Request::LeaseSave(r) => to_value(self.service()?.lease_save(r, now_ms)?),
            Request::LeaseDelete(r) => to_value(self.service()?.lease_delete(r, now_ms)?),
            Request::EmployeeSave(r) => to_value(self.service()?.employee_save(r, now_ms)?),
            Request::EmployeeDelete(r) => to_value(self.service()?.employee_delete(r, now_ms)?),
            Request::IfrsSettingsSave(r) => to_value(self.service()?.ifrs_settings_save(r, now_ms)?),
            Request::DashboardCgnc(r) => to_value(self.service()?.dashboard_cgnc(r, now_ms)?),
            Request::Treasury(r) => to_value(self.service()?.treasury(r, now_ms)?),
            Request::TreasurySetVat(r) => to_value(self.service()?.treasury_set_vat(r, now_ms)?),
            Request::TreasuryDrill(r) => to_value(self.service()?.treasury_drill(r, now_ms)?),
            Request::TreasuryPlan(r) => to_value(self.service()?.treasury_plan(r, now_ms)?),
            Request::TreasuryPlanSetDelays(r) => {
                to_value(self.service()?.treasury_plan_set_delays(r, now_ms)?)
            }
            Request::TreasuryPlanSaveFlows(r) => {
                to_value(self.service()?.treasury_plan_save_flows(r, now_ms)?)
            }
            Request::Assets(r) => to_value(self.service()?.assets(r, now_ms)?),
            Request::AssetPlan(r) => to_value(self.service()?.asset_plan(r, now_ms)?),
            Request::AssetSave(r) => to_value(self.service()?.asset_save(r, now_ms)?),
            Request::Investments(r) => to_value(self.service()?.investments(r, now_ms)?),
            Request::InvestmentSave(r) => to_value(self.service()?.investment_save(r, now_ms)?),
            Request::InvestmentDelete(r) => to_value(self.service()?.investment_delete(r, now_ms)?),
            Request::InvestmentPublish(r) => to_value(self.service()?.investment_publish(r, now_ms)?),
            Request::AssetDelete(r) => to_value(self.service()?.asset_delete(r, now_ms)?),
            Request::Receivables(r) => to_value(self.service()?.receivables(r, now_ms)?),
            Request::ReceivablesDelete(r) => to_value(self.service()?.receivables_delete(r, now_ms)?),
            Request::ProvisionGridSave(r) => to_value(self.service()?.provision_grid_save(r, now_ms)?),
            Request::ProvisionRuleSave(r) => to_value(self.service()?.provision_rule_save(r, now_ms)?),
            Request::DunningSave(r) => to_value(self.service()?.dunning_save(r, now_ms)?),
            Request::Billing(r) => to_value(self.service()?.billing(r, now_ms)?),
            Request::CustomerSave(r) => to_value(self.service()?.customer_save(r, now_ms)?),
            Request::CustomerDelete(r) => to_value(self.service()?.customer_delete(r, now_ms)?),
            Request::DocumentSave(r) => to_value(self.service()?.document_save(r, now_ms)?),
            Request::DocumentDelete(r) => to_value(self.service()?.document_delete(r, now_ms)?),
            Request::DocumentIssue(r) => to_value(self.service()?.document_issue(r, now_ms)?),
            Request::PaymentSave(r) => to_value(self.service()?.payment_save(r, now_ms)?),
            Request::PaymentDelete(r) => to_value(self.service()?.payment_delete(r, now_ms)?),
            Request::LineReport(r) => to_value(self.service()?.line_report(r, now_ms)?),
            Request::ViewReport(r) => to_value(self.service()?.view_report(r, now_ms)?),
            Request::ListViews => to_value(self.service()?.list_views(now_ms)?),
            Request::SaveView(r) => to_value(self.service()?.save_view(r, now_ms)?),
            Request::DeleteView(id) => to_value(self.service()?.delete_view(id, now_ms)?),
            Request::ListTitles => to_value(self.service()?.list_titles(now_ms)?),
            Request::SetTitle { key, text } => to_value(self.service()?.set_title(key, text, now_ms)?),
            Request::VersionsOverview => to_value(self.service()?.versions_overview(now_ms)?),
            Request::SetEntityStatus(r) => to_value(self.service()?.set_entity_status(r, now_ms)?),
            Request::PendingComments { version, entity } => {
                to_value(self.service()?.pending_comments(&version, &entity, now_ms)?)
            }
            Request::LockVersion { code } => to_value(self.service()?.lock_version(&code, now_ms)?),
            Request::UnlockVersion { code, reason } => {
                to_value(self.service()?.unlock_version(&code, &reason, now_ms)?)
            }
            Request::DuplicateVersion(r) => to_value(self.service()?.duplicate_version(r, now_ms)?),
            Request::ListComments { version } => to_value(self.service()?.list_comments(version, now_ms)?),
            Request::AddComment(c) => to_value(self.service()?.add_comment(c, now_ms)?),
            Request::SetCommentResolved { id, resolved } => {
                to_value(self.service()?.set_comment_resolved(id, resolved, now_ms)?)
            }
            Request::SetKeyMessage { id, key_message } => {
                to_value(self.service()?.set_key_message(id, key_message, now_ms)?)
            }
        }
    }

    pub fn close(&mut self, now_ms: i64, host: &mut dyn Host) {
        if let Some(mut s) = self.service.take() {
            s.lock(now_ms);
            host.closed();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::memory::MemoryRepository;

    struct TestHost;
    impl Host for TestHost {
        fn new_repository(&mut self) -> Result<Box<dyn Repository>, AppError> {
            Ok(Box::new(MemoryRepository::new()))
        }
        fn kdf(&self) -> KdfParams {
            KdfParams::TEST
        }
    }

    fn call(ws: &mut Workspace, json: &str) -> Result<Value, AppError> {
        let request: Request =
            serde_json::from_str(json).map_err(|e| AppError::invalid_input(e.to_string()))?;
        ws.handle(request, 1_798_761_600_000, &mut TestHost)
    }

    #[test]
    fn unknown_commands_are_rejected() {
        let mut ws = Workspace::default();
        assert_eq!(
            call(&mut ws, r#"{"cmd":"dropDatabase"}"#).unwrap_err().code,
            "INVALID_INPUT"
        );
        assert_eq!(
            call(&mut ws, r#"{"cmd":"structure"}"#).unwrap_err().code,
            "NO_PROJECT"
        );
    }

    #[test]
    fn create_then_lock_then_login_over_json() {
        let mut ws = Workspace::default();
        let created = call(
            &mut ws,
            r#"{"cmd":"createProject","args":{"holdingName":"H","mode":"FULL","currency":"MAD","language":"fr",
                "adminLogin":"admin","adminName":"Admin","password":"Budget-Atlas-2027!"}}"#,
        )
        .unwrap();
        assert_eq!(created["status"]["state"], "OPEN");
        assert_eq!(created["recoveryKey"].as_str().unwrap().split('-').count(), 13);
        assert_eq!(call(&mut ws, r#"{"cmd":"lock"}"#).unwrap()["state"], "LOCKED");
        let status = call(
            &mut ws,
            r#"{"cmd":"login","args":{"login":"admin","password":"Budget-Atlas-2027!"}}"#,
        )
        .unwrap();
        assert_eq!(status["session"]["role"], "GROUP_ADMIN");
    }
}
