//! Reference data of a project (PRD §3.1–3.3, ARCHITECTURE §3.2): chart of
//! accounts, mapping rules, exchange rates, driver units, materiality
//! thresholds, allocation keys, intragroup rules, axes and entity groups.
//!
//! Every record validates itself against the current settings (`Context`),
//! so the interface never decides what is acceptable.

mod cgnc_complete;
pub mod kpi_file;
pub mod mapping;
pub mod templates;
mod validate;

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::consolidation::dashboard::{KpiDirection, SectorKpiUnit};

pub use validate::{formula_known, Context};

/// Management families (PRD EX-P10, SIG presentation).
pub const FAMILIES: [&str; 11] = [
    "REVENUE",
    "OTHER_INCOME",
    "PURCHASES",
    "EXTERNAL",
    "TAXES",
    "PERSONNEL",
    "DEPRECIATION",
    "OTHER_EXPENSES",
    "FINANCIAL",
    "NON_RECURRING",
    "INCOME_TAX",
];
pub const NATURES: [&str; 2] = ["PRODUIT", "CHARGE"];
pub const MATCH_TYPES: [&str; 4] = ["EXACT", "PREFIX", "REGEX", "RANGE"];
pub const MATCH_ON: [&str; 2] = ["CODE", "LABEL"];
pub const RATE_TYPES: [&str; 3] = ["AVG", "CLOSE", "BUDGET"];
pub const AGG_MODES: [&str; 3] = ["SUM", "AVG", "LAST"];
pub const THRESHOLD_SCOPES: [&str; 3] = ["DEFAULT", "ACCOUNT", "ENTITY"];
pub const LOGICS: [&str; 2] = ["AND", "OR"];
pub const ALLOCATION_METHODS: [&str; 3] = ["DRIVER", "REVENUE", "FIXED"];
pub const UNMAPPED_POLICIES: [&str; 2] = ["BLOCK", "TO_CLASSIFY"];
/// Version types (EX-V01). `N-1` is imported as a `REALISE` of year N-1.
pub const VERSION_KINDS: [&str; 5] = [
    "BUDGET_INITIAL",
    "BUDGET_REVISE",
    "REALISE",
    "ATTERRISSAGE",
    "SCENARIO",
];
pub const MAX_AXES: usize = 3;
pub const MAX_ACCOUNT_LEVEL: u8 = 3;

/// A post of the group chart of accounts (EX-P10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Account {
    pub code: String,
    pub parent: Option<String>,
    /// 1 to 3, derived from the parent when saved.
    pub level: u8,
    pub label_fr: String,
    pub label_en: String,
    /// `PRODUIT` or `CHARGE`.
    pub nature: String,
    pub family: String,
    pub cgnc_ref: Option<String>,
    /// Activity driver of the account (EX-A03): its variance is split into
    /// volume, mix and price effects.
    #[serde(default)]
    pub driver: Option<String>,
    pub sort: i32,
}

/// Mapping rule: source code or label of an entity → group account (EX-P12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct MappingRule {
    /// Assigned by the core when empty (`<entity>-<n>`).
    pub id: String,
    pub entity: String,
    /// Lower value = applied first.
    pub priority: u32,
    pub match_type: String,
    pub match_on: String,
    pub pattern: String,
    pub account: String,
}

/// Exchange rate: 1 `from` = `rate` `to` (EX-P20). The rate is a decimal
/// kept as text (never a float).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CurrencyRate {
    pub from: String,
    pub to: String,
    /// `AAAA-MM`.
    pub period: String,
    pub rate_type: String,
    pub rate: String,
}

/// A data version (EX-V01): what the imported amounts are (budget,
/// actuals, landing, scenario) and for which fiscal year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Version {
    pub code: String,
    pub kind: String,
    pub label: String,
    pub fiscal_year: i32,
    /// A locked version is immutable (CLAUDE.md §6.9); set by the lock
    /// command only (phase 3), kept as is by a save.
    #[serde(default)]
    pub locked: bool,
    /// Rate type used to convert this version (`AVG`, `BUDGET`, `CLOSE`);
    /// `None`: budget rate for budgets and scenarios, average otherwise.
    #[serde(default)]
    pub fx_rate_type: Option<String>,
    /// Version it is compared with for the mandatory comments (EX-A04);
    /// `None`: the initial budget of the same fiscal year, for actuals,
    /// landings and revised budgets.
    #[serde(default)]
    pub reference: Option<String>,
    /// Status by entity (EX-V02): `BROUILLON` when absent. Set by the
    /// workflow commands only, kept as is by a save.
    #[serde(default)]
    pub statuses: BTreeMap<String, String>,
}

/// Unit of an activity driver (EX-P21).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DriverUnit {
    pub code: String,
    pub label_fr: String,
    pub label_en: String,
    pub unit: String,
    pub agg_mode: String,
    pub sector: Option<String>,
}

/// Materiality threshold (EX-P22): default, or override for an account or
/// an entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Threshold {
    pub scope: String,
    /// Account or entity code; empty for the default.
    pub target: String,
    /// Relative variance, in basis points (500 = 5 %).
    pub pct_bps: i32,
    /// Absolute variance, in cents.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub abs_cents: i64,
    pub logic: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AllocationTarget {
    pub bu: String,
    /// Share in basis points, for the `FIXED` method only.
    pub share_bps: Option<i32>,
}

/// Allocation key of a support BU (EX-P23, EX-C22).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AllocationKey {
    pub code: String,
    pub name: String,
    pub method: String,
    /// Driver unit code, for the `DRIVER` method.
    pub driver: Option<String>,
    pub source_bu: String,
    pub targets: Vec<AllocationTarget>,
    /// Position in the step-down cascade (1 = first).
    pub cascade_order: u32,
    pub active: bool,
}

/// Intragroup flow rule (EX-C10): an account of an entity is a flow with a
/// partner entity, or with the partner given in the imported column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IcRule {
    pub entity: String,
    pub account: String,
    /// `None`: the partner comes from the « Entité partenaire » column.
    pub partner: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AxisValue {
    pub code: String,
    pub label: String,
}

/// Transverse axis (EX-P04) with its BU assignments (BU code → value code).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Axis {
    pub code: String,
    pub name: String,
    pub values: Vec<AxisValue>,
    pub assignments: BTreeMap<String, String>,
}

/// Saved group of entities (EX-P05).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct EntityGroup {
    pub code: String,
    pub name: String,
    pub members: Vec<String>,
}

/// A named group of accounts read by the KPI formulas (`GRP`, PRD EX-K01):
/// vacations, medical consumables… whose codes differ from a chart to
/// another. Members: account codes, prefixes (`61*`) or families
/// (`FAM:PURCHASES`). A library group not saved here keeps its default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiGroup {
    pub code: String,
    pub label_fr: String,
    pub label_en: String,
    pub members: Vec<String>,
}

/// A KPI created by the user (PRD EX-K03), computed like the cards of the
/// library from its formula in the KPI language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CustomKpi {
    pub code: String,
    pub label_fr: String,
    pub label_en: String,
    /// `ALL` (every sector) or a sector code.
    pub sector: String,
    pub unit: SectorKpiUnit,
    /// Unit of a per-unit amount or of a quantity (`kpiPer.<CODE>`).
    pub per: Option<String>,
    pub direction: KpiDirection,
    pub formula: String,
    #[serde(default)]
    pub reading_fr: String,
    #[serde(default)]
    pub reading_en: String,
}

/// Target and external benchmark of a KPI (PRD EX-K03), for every entity
/// (`entity` empty) or one entity. Values are in the unit of the KPI (basis
/// points, cents, hundredths); an amount target is for the whole fiscal
/// year and is prorated over the months analysed (decision of 05/12/2026).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KpiTarget {
    pub kpi: String,
    pub entity: String,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub target: Option<i64>,
    /// Tolerance of a KPI read against a target, in basis points of the
    /// target (500 = ±5 %).
    pub tolerance_bps: i32,
    /// External benchmark (sector average, public study…) and its source.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub benchmark: Option<i64>,
    #[serde(default)]
    pub benchmark_source: String,
}

pub fn kpi_target_key(kpi: &str, entity: &str) -> String {
    format!("{kpi}:{entity}")
}

/// Any savable record, tagged by kind (the IPC allow-list of settings).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum SettingRecord {
    Account(Account),
    MappingRule(MappingRule),
    Rate(CurrencyRate),
    Driver(DriverUnit),
    Threshold(Threshold),
    AllocationKey(AllocationKey),
    IcRule(IcRule),
    Axis(Axis),
    Group(EntityGroup),
    Version(Version),
    KpiGroup(KpiGroup),
    CustomKpi(CustomKpi),
    KpiTarget(KpiTarget),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum SettingKind {
    Account,
    MappingRule,
    Rate,
    Driver,
    Threshold,
    AllocationKey,
    IcRule,
    Axis,
    Group,
    Version,
    KpiGroup,
    CustomKpi,
    KpiTarget,
}

impl SettingKind {
    pub const ALL: [SettingKind; 13] = [
        SettingKind::Account,
        SettingKind::MappingRule,
        SettingKind::Rate,
        SettingKind::Driver,
        SettingKind::Threshold,
        SettingKind::AllocationKey,
        SettingKind::IcRule,
        SettingKind::Axis,
        SettingKind::Group,
        SettingKind::Version,
        SettingKind::KpiGroup,
        SettingKind::CustomKpi,
        SettingKind::KpiTarget,
    ];

    /// Storage name (catalog table) and audit object type.
    pub const fn name(self) -> &'static str {
        match self {
            SettingKind::Account => "account",
            SettingKind::MappingRule => "mapping_rule",
            SettingKind::Rate => "currency_rate",
            SettingKind::Driver => "driver_unit",
            SettingKind::Threshold => "threshold",
            SettingKind::AllocationKey => "allocation_key",
            SettingKind::IcRule => "ic_rule",
            SettingKind::Axis => "axis",
            SettingKind::Group => "entity_group",
            SettingKind::Version => "version",
            SettingKind::KpiGroup => "kpi_group",
            SettingKind::CustomKpi => "custom_kpi",
            SettingKind::KpiTarget => "kpi_target",
        }
    }
}

impl SettingRecord {
    pub fn kind(&self) -> SettingKind {
        match self {
            SettingRecord::Account(_) => SettingKind::Account,
            SettingRecord::MappingRule(_) => SettingKind::MappingRule,
            SettingRecord::Rate(_) => SettingKind::Rate,
            SettingRecord::Driver(_) => SettingKind::Driver,
            SettingRecord::Threshold(_) => SettingKind::Threshold,
            SettingRecord::AllocationKey(_) => SettingKind::AllocationKey,
            SettingRecord::IcRule(_) => SettingKind::IcRule,
            SettingRecord::Axis(_) => SettingKind::Axis,
            SettingRecord::Group(_) => SettingKind::Group,
            SettingRecord::Version(_) => SettingKind::Version,
            SettingRecord::KpiGroup(_) => SettingKind::KpiGroup,
            SettingRecord::CustomKpi(_) => SettingKind::CustomKpi,
            SettingRecord::KpiTarget(_) => SettingKind::KpiTarget,
        }
    }

    /// Unique key within its kind.
    pub fn key(&self) -> String {
        match self {
            SettingRecord::Account(a) => a.code.clone(),
            SettingRecord::MappingRule(r) => r.id.clone(),
            SettingRecord::Rate(r) => rate_key(r),
            SettingRecord::Driver(d) => d.code.clone(),
            SettingRecord::Threshold(t) => threshold_key(&t.scope, &t.target),
            SettingRecord::AllocationKey(k) => k.code.clone(),
            SettingRecord::IcRule(r) => format!("{}:{}", r.entity, r.account),
            SettingRecord::Axis(a) => a.code.clone(),
            SettingRecord::Group(g) => g.code.clone(),
            SettingRecord::Version(v) => v.code.clone(),
            SettingRecord::KpiGroup(g) => g.code.clone(),
            SettingRecord::CustomKpi(k) => k.code.clone(),
            SettingRecord::KpiTarget(t) => kpi_target_key(&t.kpi, &t.entity),
        }
    }

    /// Sort position in listings.
    pub fn sort(&self) -> i64 {
        match self {
            SettingRecord::Account(a) => i64::from(a.sort),
            SettingRecord::MappingRule(r) => i64::from(r.priority),
            SettingRecord::AllocationKey(k) => i64::from(k.cascade_order),
            _ => 0,
        }
    }
}

pub fn rate_key(r: &CurrencyRate) -> String {
    format!("{}:{}:{}:{}", r.from, r.to, r.period, r.rate_type)
}

pub fn threshold_key(scope: &str, target: &str) -> String {
    if scope == "DEFAULT" {
        "DEFAULT".to_owned()
    } else {
        format!("{scope}:{target}")
    }
}

/// All reference data, as sent to the interface.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProjectSettings {
    pub accounts: Vec<Account>,
    pub mapping_rules: Vec<MappingRule>,
    pub rates: Vec<CurrencyRate>,
    pub drivers: Vec<DriverUnit>,
    pub thresholds: Vec<Threshold>,
    pub allocation_keys: Vec<AllocationKey>,
    pub ic_rules: Vec<IcRule>,
    pub axes: Vec<Axis>,
    pub groups: Vec<EntityGroup>,
    #[serde(default)]
    pub versions: Vec<Version>,
    #[serde(default)]
    pub kpi_groups: Vec<KpiGroup>,
    #[serde(default)]
    pub custom_kpis: Vec<CustomKpi>,
    #[serde(default)]
    pub kpi_targets: Vec<KpiTarget>,
}

impl ProjectSettings {
    /// Adds or replaces a record (in-memory view used for validation).
    pub fn put(&mut self, record: SettingRecord) {
        fn upsert<T>(list: &mut Vec<T>, item: T, same: impl Fn(&T) -> bool) {
            match list.iter_mut().find(|x| same(x)) {
                Some(slot) => *slot = item,
                None => list.push(item),
            }
        }
        match record {
            SettingRecord::Account(a) => {
                let code = a.code.clone();
                upsert(&mut self.accounts, a, |x| x.code == code);
            }
            SettingRecord::MappingRule(r) => {
                let id = r.id.clone();
                upsert(&mut self.mapping_rules, r, |x| x.id == id);
            }
            SettingRecord::Rate(r) => {
                let key = rate_key(&r);
                upsert(&mut self.rates, r, |x| rate_key(x) == key);
            }
            SettingRecord::Driver(d) => {
                let code = d.code.clone();
                upsert(&mut self.drivers, d, |x| x.code == code);
            }
            SettingRecord::Threshold(t) => {
                let key = threshold_key(&t.scope, &t.target);
                upsert(&mut self.thresholds, t, |x| {
                    threshold_key(&x.scope, &x.target) == key
                });
            }
            SettingRecord::AllocationKey(k) => {
                let code = k.code.clone();
                upsert(&mut self.allocation_keys, k, |x| x.code == code);
            }
            SettingRecord::IcRule(r) => {
                let (e, a) = (r.entity.clone(), r.account.clone());
                upsert(&mut self.ic_rules, r, |x| x.entity == e && x.account == a);
            }
            SettingRecord::Axis(a) => {
                let code = a.code.clone();
                upsert(&mut self.axes, a, |x| x.code == code);
            }
            SettingRecord::Group(g) => {
                let code = g.code.clone();
                upsert(&mut self.groups, g, |x| x.code == code);
            }
            SettingRecord::Version(v) => {
                let code = v.code.clone();
                upsert(&mut self.versions, v, |x| x.code == code);
            }
            SettingRecord::KpiGroup(g) => {
                let code = g.code.clone();
                upsert(&mut self.kpi_groups, g, |x| x.code == code);
            }
            SettingRecord::CustomKpi(k) => {
                let code = k.code.clone();
                upsert(&mut self.custom_kpis, k, |x| x.code == code);
            }
            SettingRecord::KpiTarget(t) => {
                let key = kpi_target_key(&t.kpi, &t.entity);
                upsert(&mut self.kpi_targets, t, |x| {
                    kpi_target_key(&x.kpi, &x.entity) == key
                });
            }
        }
    }

    /// Sorted for display: accounts by tree order, rules by priority…
    pub fn sorted(mut self) -> Self {
        self.accounts
            .sort_by(|a, b| (a.sort, &a.code).cmp(&(b.sort, &b.code)));
        self.mapping_rules
            .sort_by(|a, b| (&a.entity, a.priority, &a.id).cmp(&(&b.entity, b.priority, &b.id)));
        self.rates
            .sort_by(|a, b| (&b.period, &a.from, &a.rate_type).cmp(&(&a.period, &b.from, &b.rate_type)));
        self.drivers.sort_by(|a, b| a.code.cmp(&b.code));
        self.thresholds
            .sort_by_key(|t| (t.scope != "DEFAULT", t.scope.clone(), t.target.clone()));
        self.allocation_keys
            .sort_by(|a, b| (a.cascade_order, &a.code).cmp(&(b.cascade_order, &b.code)));
        self.ic_rules
            .sort_by(|a, b| (&a.entity, &a.account).cmp(&(&b.entity, &b.account)));
        self.axes.sort_by(|a, b| a.code.cmp(&b.code));
        self.groups.sort_by(|a, b| a.code.cmp(&b.code));
        self.kpi_groups.sort_by(|a, b| a.code.cmp(&b.code));
        self.custom_kpis.sort_by(|a, b| a.code.cmp(&b.code));
        self.kpi_targets
            .sort_by(|a, b| (&a.kpi, &a.entity).cmp(&(&b.kpi, &b.entity)));
        self.versions
            .sort_by(|a, b| (b.fiscal_year, &a.kind, &a.code).cmp(&(a.fiscal_year, &b.kind, &b.code)));
        self
    }
}

/// Holding settings (EX-P01) and project options, edited together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct HoldingSettings {
    pub holding_name: String,
    pub currency: String,
    /// `#RRGGBB`, or `None` for the default accent.
    pub accent: Option<String>,
    /// `data:image/png;base64,…` or `data:image/svg+xml;base64,…`.
    pub logo: Option<String>,
    pub idle_minutes: u32,
    /// What an unmapped import line does (EX-P13).
    pub unmapped_policy: String,
}

/// Largest accepted logo (data URL length, about 375 KB of image).
pub const MAX_LOGO_LEN: usize = 500_000;

impl HoldingSettings {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !validate::text_ok(&self.holding_name, 120) {
            return Err("validation.name");
        }
        if !validate::currency_ok(&self.currency) {
            return Err("validation.currency");
        }
        if let Some(a) = &self.accent {
            let hex = a.strip_prefix('#').unwrap_or("");
            if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err("validation.accent");
            }
        }
        if let Some(logo) = &self.logo {
            let ok_prefix =
                logo.starts_with("data:image/png;base64,") || logo.starts_with("data:image/svg+xml;base64,");
            let payload = logo.split_once(',').map(|(_, p)| p).unwrap_or("");
            let ok_payload = payload
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='));
            if !ok_prefix || !ok_payload || logo.len() > MAX_LOGO_LEN {
                return Err("validation.logo");
            }
        }
        if !(1..=240).contains(&self.idle_minutes) {
            return Err("validation.idleMinutes");
        }
        if !UNMAPPED_POLICIES.contains(&self.unmapped_policy.as_str()) {
            return Err("validation.unmappedPolicy");
        }
        Ok(())
    }
}

/// Parses a decimal rate written with a dot or a comma (« 10,85 »).
pub fn parse_rate(text: &str) -> Option<Decimal> {
    let normalized = text.trim().replace(',', ".");
    let plain = normalized.chars().all(|c| c.is_ascii_digit() || c == '.')
        && normalized.matches('.').count() <= 1
        && !normalized.starts_with('.')
        && !normalized.ends_with('.');
    if !plain {
        return None;
    }
    let value: Decimal = normalized.parse().ok()?;
    (value > Decimal::ZERO && value.scale() <= 10 && value < Decimal::from(1_000_000)).then_some(value)
}

/// Materiality test (EX-P22), in integers: |actual − budget| above the
/// absolute threshold and/or above `pct_bps` of |budget|.
pub fn is_significant(threshold: &Threshold, actual_cents: i64, budget_cents: i64) -> bool {
    let variance = (i128::from(actual_cents) - i128::from(budget_cents)).abs();
    let over_abs = variance > i128::from(threshold.abs_cents);
    // variance / |budget| > pct / 10 000, without division.
    let over_pct = variance * 10_000 > i128::from(threshold.pct_bps) * i128::from(budget_cents).abs();
    match threshold.logic.as_str() {
        "OR" => over_abs || over_pct,
        _ => over_abs && over_pct,
    }
}

/// Threshold that applies to an account of an entity: the account override,
/// then the entity override, then the default (decision of phase 1, to be
/// confirmed by the owner).
pub fn threshold_for<'a>(thresholds: &'a [Threshold], entity: &str, account: &str) -> Option<&'a Threshold> {
    let find = |scope: &str, target: &str| {
        thresholds
            .iter()
            .find(|t| t.scope == scope && (scope == "DEFAULT" || t.target == target))
    };
    find("ACCOUNT", account)
        .or_else(|| find("ENTITY", entity))
        .or_else(|| find("DEFAULT", ""))
}

/// One line of a pasted rate table: `FROM;TO;AAAA-MM;TYPE;RATE`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LineError {
    pub line: u32,
    pub message_key: String,
}

/// Parses pasted rates (CSV with `;`, `,` or tab). Header lines and blank
/// lines are skipped; each line is validated like a typed rate.
pub fn parse_rates(text: &str, ctx: &Context<'_>) -> (Vec<CurrencyRate>, Vec<LineError>) {
    let mut rates = Vec::new();
    let mut errors = Vec::new();
    for (index, raw) in text.lines().enumerate().take(5_000) {
        let line = raw.trim();
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        if line.is_empty()
            || line.to_ascii_lowercase().starts_with("from")
            || line.to_ascii_lowercase().starts_with("de")
        {
            continue;
        }
        let sep = if line.contains(';') {
            ';'
        } else if line.contains('\t') {
            '\t'
        } else {
            ','
        };
        let cells: Vec<&str> = line.split(sep).map(str::trim).collect();
        if cells.len() != 5 {
            errors.push(LineError {
                line: number,
                message_key: "validation.rateColumns".into(),
            });
            continue;
        }
        let rate = CurrencyRate {
            from: cells[0].to_ascii_uppercase(),
            to: cells[1].to_ascii_uppercase(),
            period: cells[2].to_owned(),
            rate_type: cells[3].to_ascii_uppercase(),
            rate: cells[4].replace(',', "."),
        };
        match ctx.validate(&SettingRecord::Rate(rate.clone())) {
            Ok(()) => rates.push(rate),
            Err(key) => errors.push(LineError {
                line: number,
                message_key: key.into(),
            }),
        }
    }
    (rates, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn threshold(logic: &str) -> Threshold {
        Threshold {
            scope: "DEFAULT".into(),
            target: String::new(),
            pct_bps: 500,
            abs_cents: 5_000_000,
            logic: logic.into(),
        }
    }

    #[test]
    fn materiality_uses_both_conditions_with_and() {
        let t = threshold("AND");
        // 10 % of 1 000 000 MAD = 100 000 MAD: over 5 % and over 50 000 MAD.
        assert!(is_significant(&t, 110_000_000, 100_000_000));
        // 6 % of 100 000 MAD = 6 000 MAD: over 5 % but under 50 000 MAD.
        assert!(!is_significant(&t, 10_600_000, 10_000_000));
        // Exactly 5 % is not above the threshold.
        assert!(!is_significant(&t, 2_100_000_000, 2_000_000_000));
        // A zero budget: any variance is above the percentage.
        assert!(is_significant(&t, 6_000_000, 0));
    }

    #[test]
    fn materiality_with_or() {
        let t = threshold("OR");
        assert!(is_significant(&t, 10_600_000, 10_000_000));
        assert!(!is_significant(&t, 10_000_100, 10_000_000));
    }

    #[test]
    fn the_most_specific_threshold_applies() {
        let mut list = vec![threshold("AND")];
        list.push(Threshold {
            scope: "ENTITY".into(),
            target: "UA".into(),
            ..threshold("OR")
        });
        list.push(Threshold {
            scope: "ACCOUNT".into(),
            target: "6171".into(),
            pct_bps: 200,
            ..threshold("AND")
        });
        assert_eq!(threshold_for(&list, "UA", "6171").map(|t| t.pct_bps), Some(200));
        assert_eq!(
            threshold_for(&list, "UA", "6131").map(|t| t.logic.as_str()),
            Some("OR")
        );
        assert_eq!(
            threshold_for(&list, "CC", "6131").map(|t| t.scope.as_str()),
            Some("DEFAULT")
        );
    }

    #[test]
    fn rates_are_decimals_never_floats() {
        assert_eq!(parse_rate("10,8512"), "10.8512".parse().ok());
        assert_eq!(parse_rate("0"), None);
        assert_eq!(parse_rate("-1"), None);
        assert_eq!(parse_rate("1e3"), None);
        assert_eq!(parse_rate("abc"), None);
    }

    #[test]
    fn holding_settings_reject_unsafe_logos() {
        let base = HoldingSettings {
            holding_name: "Groupe".into(),
            currency: "MAD".into(),
            accent: Some("#0E8A5F".into()),
            logo: Some("data:image/png;base64,iVBORw0KGgo=".into()),
            idle_minutes: 10,
            unmapped_policy: "BLOCK".into(),
        };
        assert!(base.validate().is_ok());
        let html = HoldingSettings {
            logo: Some("data:text/html;base64,PHNjcmlwdD4=".into()),
            ..base.clone()
        };
        assert_eq!(html.validate(), Err("validation.logo"));
        let injected = HoldingSettings {
            logo: Some("data:image/png;base64,abc\"onerror=x".into()),
            ..base.clone()
        };
        assert_eq!(injected.validate(), Err("validation.logo"));
        let accent = HoldingSettings {
            accent: Some("red".into()),
            ..base
        };
        assert_eq!(accent.validate(), Err("validation.accent"));
    }
}
