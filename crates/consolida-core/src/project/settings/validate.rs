//! Validation of reference data against the rest of the project, and
//! referential integrity on deletion.

use std::collections::BTreeSet;

use super::mapping;
use super::{
    parse_rate, Account, AllocationKey, Axis, CurrencyRate, CustomKpi, DriverUnit, EntityGroup, IcRule,
    KpiGroup, KpiTarget, MappingRule, ProjectSettings, SettingKind, SettingRecord, Threshold, Version,
    AGG_MODES, ALLOCATION_METHODS, FAMILIES, LOGICS, MATCH_ON, MATCH_TYPES, MAX_ACCOUNT_LEVEL, MAX_AXES,
    NATURES, RATE_TYPES, THRESHOLD_SCOPES, VERSION_KINDS,
};
use crate::consolidation::dashboard::{
    SectorKpiUnit, ALL_SECTORS, DEFAULT_GROUPS, LIBRARY, PER_UNIT_CODES, QUANTITY_CODES,
};
use crate::consolidation::formula::{check, parse, Known, Selector};
use crate::project::model::{BusinessUnit, Entity};

pub(crate) fn code_ok(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 20
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub(crate) fn text_ok(text: &str, max: usize) -> bool {
    !text.trim().is_empty() && text.chars().count() <= max && !text.chars().any(char::is_control)
}

pub(crate) fn currency_ok(code: &str) -> bool {
    code.len() == 3 && code.chars().all(|c| c.is_ascii_uppercase())
}

fn period_ok(period: &str) -> bool {
    let bytes = period.as_bytes();
    if bytes.len() != 7 || bytes[4] != b'-' {
        return false;
    }
    let (year, month) = (&period[..4], &period[5..]);
    year.chars().all(|c| c.is_ascii_digit())
        && month.parse::<u32>().is_ok_and(|m| (1..=12).contains(&m))
        && year.parse::<u32>().is_ok_and(|y| (2000..=2100).contains(&y))
}

/// Codes a KPI formula may read in this project.
pub fn formula_known(s: &ProjectSettings) -> Known<'_> {
    let mut groups: Vec<&str> = DEFAULT_GROUPS.iter().map(|g| g.code).collect();
    groups.extend(s.kpi_groups.iter().map(|g| g.code.as_str()));
    Known {
        families: &FAMILIES,
        accounts: s.accounts.iter().map(|a| a.code.as_str()).collect(),
        groups,
        drivers: Some(s.drivers.iter().map(|d| d.code.as_str()).collect()),
    }
}

/// What a record is checked against.
pub struct Context<'a> {
    pub entities: &'a [Entity],
    pub bus: &'a [BusinessUnit],
    pub settings: &'a ProjectSettings,
}

impl Context<'_> {
    fn entity(&self, code: &str) -> bool {
        self.entities.iter().any(|e| e.code == code)
    }

    fn bu(&self, code: &str) -> Option<&BusinessUnit> {
        self.bus.iter().find(|b| b.code == code)
    }

    fn account(&self, code: &str) -> Option<&Account> {
        self.settings.accounts.iter().find(|a| a.code == code)
    }

    /// Validates a record; returns the i18n key of the first problem.
    pub fn validate(&self, record: &SettingRecord) -> Result<(), &'static str> {
        match record {
            SettingRecord::Account(a) => self.account_ok(a),
            SettingRecord::MappingRule(r) => self.rule_ok(r),
            SettingRecord::Rate(r) => rate_ok(r),
            SettingRecord::Driver(d) => driver_ok(d),
            SettingRecord::Threshold(t) => self.threshold_ok(t),
            SettingRecord::AllocationKey(k) => self.key_ok(k),
            SettingRecord::IcRule(r) => self.ic_ok(r),
            SettingRecord::Axis(a) => self.axis_ok(a),
            SettingRecord::Group(g) => self.group_ok(g),
            SettingRecord::KpiGroup(g) => self.kpi_group_ok(g),
            SettingRecord::CustomKpi(k) => self.custom_kpi_ok(k),
            SettingRecord::KpiTarget(t) => self.kpi_target_ok(t),
            SettingRecord::Version(v) => version_ok(v),
        }
    }

    /// Level of an account from its parent (1 without parent).
    pub fn account_level(&self, parent: Option<&str>) -> u8 {
        parent
            .and_then(|p| self.account(p))
            .map_or(1, |p| p.level.saturating_add(1))
    }

    fn account_ok(&self, a: &Account) -> Result<(), &'static str> {
        if !code_ok(&a.code) {
            return Err("validation.code");
        }
        if !text_ok(&a.label_fr, 120) || !text_ok(&a.label_en, 120) {
            return Err("validation.label");
        }
        if !NATURES.contains(&a.nature.as_str()) {
            return Err("validation.nature");
        }
        if !FAMILIES.contains(&a.family.as_str()) {
            return Err("validation.family");
        }
        let expected = match a.family.as_str() {
            "REVENUE" | "OTHER_INCOME" => Some("PRODUIT"),
            "FINANCIAL" | "NON_RECURRING" => None,
            _ => Some("CHARGE"),
        };
        if expected.is_some_and(|n| n != a.nature) {
            return Err("validation.familyNature");
        }
        if let Some(cgnc) = &a.cgnc_ref {
            if cgnc.len() > 20 || !cgnc.chars().all(|c| c.is_ascii_alphanumeric()) {
                return Err("validation.cgnc");
            }
        }
        if let Some(driver) = &a.driver {
            if !self.settings.drivers.iter().any(|d| &d.code == driver) {
                return Err("validation.unknownDriver");
            }
        }
        if let Some(parent_code) = &a.parent {
            if parent_code == &a.code {
                return Err("validation.parentCycle");
            }
            let parent = self.account(parent_code).ok_or("validation.unknownParent")?;
            if parent.level >= MAX_ACCOUNT_LEVEL {
                return Err("validation.accountLevel");
            }
            if parent.nature != a.nature {
                return Err("validation.parentNature");
            }
            // The parent must not be a descendant of this account.
            let mut cursor = parent.parent.clone();
            let mut guard = 0;
            while let Some(code) = cursor {
                if code == a.code || guard > 10 {
                    return Err("validation.parentCycle");
                }
                guard += 1;
                cursor = self.account(&code).and_then(|p| p.parent.clone());
            }
        }
        if a.level != self.account_level(a.parent.as_deref()) {
            return Err("validation.accountLevel");
        }
        // Moving a branch must keep its children within 3 levels.
        let depth_below = self.depth_below(&a.code);
        if usize::from(a.level) + depth_below > usize::from(MAX_ACCOUNT_LEVEL) {
            return Err("validation.accountLevel");
        }
        Ok(())
    }

    fn depth_below(&self, code: &str) -> usize {
        self.settings
            .accounts
            .iter()
            .filter(|c| c.parent.as_deref() == Some(code))
            .map(|c| 1 + self.depth_below(&c.code))
            .max()
            .unwrap_or(0)
    }

    fn rule_ok(&self, r: &MappingRule) -> Result<(), &'static str> {
        if r.id.is_empty() || r.id.len() > 40 {
            return Err("validation.code");
        }
        if !self.entity(&r.entity) {
            return Err("errors.unknownEntity");
        }
        if !MATCH_TYPES.contains(&r.match_type.as_str()) || !MATCH_ON.contains(&r.match_on.as_str()) {
            return Err("validation.matchType");
        }
        if r.priority > 9_999 {
            return Err("validation.priority");
        }
        mapping::compile(r).map_err(|_| "validation.pattern")?;
        if self.account(&r.account).is_none() {
            return Err("validation.unknownAccount");
        }
        Ok(())
    }

    fn threshold_ok(&self, t: &Threshold) -> Result<(), &'static str> {
        if !THRESHOLD_SCOPES.contains(&t.scope.as_str()) || !LOGICS.contains(&t.logic.as_str()) {
            return Err("validation.thresholdScope");
        }
        match t.scope.as_str() {
            "DEFAULT" if !t.target.is_empty() => return Err("validation.thresholdScope"),
            "ACCOUNT" if self.account(&t.target).is_none() => return Err("validation.unknownAccount"),
            "ENTITY" if !self.entity(&t.target) => return Err("errors.unknownEntity"),
            _ => {}
        }
        if !(0..=100_000).contains(&t.pct_bps) || t.abs_cents < 0 {
            return Err("validation.thresholdValue");
        }
        Ok(())
    }

    fn key_ok(&self, k: &AllocationKey) -> Result<(), &'static str> {
        if !code_ok(&k.code) {
            return Err("validation.code");
        }
        if !text_ok(&k.name, 120) {
            return Err("validation.name");
        }
        if !ALLOCATION_METHODS.contains(&k.method.as_str()) {
            return Err("validation.allocationMethod");
        }
        let source = self.bu(&k.source_bu).ok_or("validation.unknownBu")?;
        if source.role != "SUPPORT" {
            return Err("validation.sourceNotSupport");
        }
        if k.targets.is_empty() || k.targets.len() > 200 {
            return Err("validation.targets");
        }
        let mut seen = BTreeSet::new();
        for t in &k.targets {
            if t.bu == k.source_bu || !seen.insert(t.bu.as_str()) || self.bu(&t.bu).is_none() {
                return Err("validation.targets");
            }
        }
        match k.method.as_str() {
            "FIXED" => {
                let mut total: i64 = 0;
                for t in &k.targets {
                    let share = t.share_bps.ok_or("validation.shares")?;
                    if share <= 0 {
                        return Err("validation.shares");
                    }
                    total += i64::from(share);
                }
                if total != 10_000 {
                    return Err("validation.sharesTotal");
                }
            }
            "DRIVER" => {
                let driver = k.driver.as_deref().ok_or("validation.driverRequired")?;
                if !self.settings.drivers.iter().any(|d| d.code == driver) {
                    return Err("validation.driverRequired");
                }
            }
            _ => {}
        }
        if !(1..=99).contains(&k.cascade_order) {
            return Err("validation.cascadeOrder");
        }
        // Step-down cascade: once a BU is allocated, no later key may
        // allocate to it again (otherwise costs would loop).
        for other in self
            .settings
            .allocation_keys
            .iter()
            .filter(|o| o.code != k.code && o.active)
        {
            let later_targets_me =
                other.cascade_order > k.cascade_order && other.targets.iter().any(|t| t.bu == k.source_bu);
            let i_target_earlier =
                other.cascade_order < k.cascade_order && k.targets.iter().any(|t| t.bu == other.source_bu);
            let same_step_cross = other.cascade_order == k.cascade_order
                && (other.targets.iter().any(|t| t.bu == k.source_bu)
                    || k.targets.iter().any(|t| t.bu == other.source_bu));
            if k.active && (later_targets_me || i_target_earlier || same_step_cross) {
                return Err("validation.cascadeCycle");
            }
        }
        Ok(())
    }

    fn ic_ok(&self, r: &IcRule) -> Result<(), &'static str> {
        if !self.entity(&r.entity) {
            return Err("errors.unknownEntity");
        }
        if self.account(&r.account).is_none() {
            return Err("validation.unknownAccount");
        }
        if let Some(p) = &r.partner {
            if p == &r.entity || !self.entity(p) {
                return Err("validation.partner");
            }
        }
        Ok(())
    }

    fn axis_ok(&self, a: &Axis) -> Result<(), &'static str> {
        if !code_ok(&a.code) {
            return Err("validation.code");
        }
        if !text_ok(&a.name, 60) {
            return Err("validation.name");
        }
        let others = self.settings.axes.iter().filter(|x| x.code != a.code).count();
        if others >= MAX_AXES {
            return Err("validation.maxAxes");
        }
        if a.values.len() > 100 {
            return Err("validation.axisValues");
        }
        let mut seen = BTreeSet::new();
        for v in &a.values {
            if !code_ok(&v.code) || !text_ok(&v.label, 60) || !seen.insert(v.code.as_str()) {
                return Err("validation.axisValues");
            }
        }
        for (bu, value) in &a.assignments {
            if self.bu(bu).is_none() {
                return Err("validation.unknownBu");
            }
            if !seen.contains(value.as_str()) {
                return Err("validation.axisValues");
            }
        }
        Ok(())
    }

    fn group_ok(&self, g: &EntityGroup) -> Result<(), &'static str> {
        if !code_ok(&g.code) {
            return Err("validation.code");
        }
        if !text_ok(&g.name, 80) {
            return Err("validation.name");
        }
        let mut seen = BTreeSet::new();
        if g.members.is_empty()
            || g.members
                .iter()
                .any(|m| !self.entity(m) || !seen.insert(m.as_str()))
        {
            return Err("validation.members");
        }
        Ok(())
    }

    /// Members: an account of the chart, a prefix of one (`61*`) or a
    /// family (`FAM:PURCHASES`); a group may be empty (not used yet).
    fn kpi_group_ok(&self, g: &KpiGroup) -> Result<(), &'static str> {
        if !code_ok(&g.code) {
            return Err("validation.code");
        }
        if !text_ok(&g.label_fr, 80) || !text_ok(&g.label_en, 80) {
            return Err("validation.name");
        }
        let mut seen = BTreeSet::new();
        let member_ok = |m: &str| match m.strip_prefix("FAM:") {
            Some(f) => FAMILIES.contains(&f),
            None => {
                let prefix = m.strip_suffix('*');
                self.settings.accounts.iter().any(|a| match prefix {
                    Some(p) => !p.is_empty() && a.code.starts_with(p),
                    None => a.code == m,
                })
            }
        };
        if g.members.len() > 50
            || g.members
                .iter()
                .any(|m| !seen.insert(m.as_str()) || !member_ok(m))
        {
            return Err("validation.kpiGroupMembers");
        }
        Ok(())
    }

    fn formula_known(&self) -> Known<'_> {
        formula_known(self.settings)
    }

    fn custom_kpi_ok(&self, k: &CustomKpi) -> Result<(), &'static str> {
        if !code_ok(&k.code) || LIBRARY.iter().any(|l| l.code == k.code) {
            return Err("validation.kpiCode");
        }
        if !text_ok(&k.label_fr, 80) || !text_ok(&k.label_en, 80) {
            return Err("validation.name");
        }
        let reading_ok = |t: &str| t.chars().count() <= 300 && !t.chars().any(char::is_control);
        if !reading_ok(&k.reading_fr) || !reading_ok(&k.reading_en) {
            return Err("validation.kpiReading");
        }
        if k.sector != ALL_SECTORS && !text_ok(&k.sector, 40) {
            return Err("validation.sector");
        }
        let allowed: &[&str] = match k.unit {
            SectorKpiUnit::MoneyPerUnit => &PER_UNIT_CODES,
            SectorKpiUnit::Quantity => &QUANTITY_CODES,
            _ => &[],
        };
        let per_ok = match &k.per {
            Some(p) => allowed.contains(&p.as_str()),
            None => allowed.is_empty(),
        };
        if !per_ok {
            return Err("validation.kpiPer");
        }
        let expr = parse(&k.formula).map_err(|_| "validation.kpiFormula")?;
        check(&expr, &self.formula_known()).map_err(|_| "validation.kpiFormula")
    }

    fn kpi_target_ok(&self, t: &KpiTarget) -> Result<(), &'static str> {
        let known = LIBRARY.iter().any(|l| l.code == t.kpi)
            || self.settings.custom_kpis.iter().any(|k| k.code == t.kpi);
        if !known {
            return Err("validation.kpiUnknown");
        }
        if !t.entity.is_empty() && !self.entity(&t.entity) {
            return Err("validation.entity");
        }
        if t.target.is_none() && t.benchmark.is_none() {
            return Err("validation.kpiTargetEmpty");
        }
        if !(0..=10_000).contains(&t.tolerance_bps) {
            return Err("validation.kpiTolerance");
        }
        if t.benchmark_source.chars().count() > 120 || t.benchmark_source.chars().any(char::is_control) {
            return Err("validation.kpiSource");
        }
        Ok(())
    }

    /// Whether a custom KPI formula reads this selector.
    fn custom_reads(&self, wanted: &Selector) -> bool {
        self.settings
            .custom_kpis
            .iter()
            .filter_map(|k| parse(&k.formula).ok())
            .any(|e| e.selectors().contains(wanted))
    }

    /// Referential integrity: a record still used elsewhere cannot go.
    pub fn can_delete(&self, kind: SettingKind, key: &str) -> Result<(), &'static str> {
        let s = self.settings;
        let used = match kind {
            SettingKind::Account => {
                s.accounts.iter().any(|a| a.parent.as_deref() == Some(key))
                    || s.mapping_rules.iter().any(|r| r.account == key)
                    || s.ic_rules.iter().any(|r| r.account == key)
                    || s.thresholds
                        .iter()
                        .any(|t| t.scope == "ACCOUNT" && t.target == key)
                    || self.custom_reads(&Selector::Account(key.to_owned()))
            }
            SettingKind::Driver => {
                s.allocation_keys.iter().any(|k| k.driver.as_deref() == Some(key))
                    || s.accounts.iter().any(|a| a.driver.as_deref() == Some(key))
                    || self.custom_reads(&Selector::Driver(key.to_owned()))
            }
            // A library group falls back to its default when deleted.
            SettingKind::KpiGroup => {
                !DEFAULT_GROUPS.iter().any(|g| g.code == key)
                    && self.custom_reads(&Selector::Group(key.to_owned()))
            }
            SettingKind::CustomKpi => s.kpi_targets.iter().any(|t| t.kpi == key),
            _ => false,
        };
        if used {
            Err("errors.inUse")
        } else {
            Ok(())
        }
    }
}

fn rate_ok(r: &CurrencyRate) -> Result<(), &'static str> {
    if !currency_ok(&r.from) || !currency_ok(&r.to) || r.from == r.to {
        return Err("validation.currency");
    }
    if !period_ok(&r.period) {
        return Err("validation.period");
    }
    if !RATE_TYPES.contains(&r.rate_type.as_str()) {
        return Err("validation.rateType");
    }
    if parse_rate(&r.rate).is_none() || r.rate.contains(',') {
        return Err("validation.rate");
    }
    Ok(())
}

fn version_ok(v: &Version) -> Result<(), &'static str> {
    if !code_ok(&v.code) {
        return Err("validation.code");
    }
    if !VERSION_KINDS.contains(&v.kind.as_str()) {
        return Err("validation.versionKind");
    }
    if !text_ok(&v.label, 80) {
        return Err("validation.label");
    }
    if !(2000..=2100).contains(&v.fiscal_year) {
        return Err("validation.fiscalYear");
    }
    if v.fx_rate_type
        .as_deref()
        .is_some_and(|t| !t.is_empty() && !RATE_TYPES.contains(&t))
    {
        return Err("validation.rateType");
    }
    Ok(())
}

fn driver_ok(d: &DriverUnit) -> Result<(), &'static str> {
    if !code_ok(&d.code) {
        return Err("validation.code");
    }
    if !text_ok(&d.label_fr, 80) || !text_ok(&d.label_en, 80) {
        return Err("validation.label");
    }
    if !text_ok(&d.unit, 20) {
        return Err("validation.unit");
    }
    if !AGG_MODES.contains(&d.agg_mode.as_str()) {
        return Err("validation.aggMode");
    }
    if d.sector.as_ref().is_some_and(|s| !text_ok(s, 40)) {
        return Err("validation.sector");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{AllocationTarget, AxisValue};
    use super::*;

    fn entity(code: &str) -> Entity {
        Entity {
            code: code.into(),
            name: code.into(),
            sector: "OTHER".into(),
            currency: "MAD".into(),
            fy_start_month: 1,
            ownership_bps: 10_000,
            in_scope_from: None,
            in_scope_to: None,
            active: true,
        }
    }

    fn bu(code: &str, entity: &str, role: &str) -> BusinessUnit {
        BusinessUnit {
            code: code.into(),
            name: code.into(),
            entity: entity.into(),
            budget_type: "MIXTE".into(),
            role: role.into(),
            owner: String::new(),
            active: true,
        }
    }

    fn account(code: &str, parent: Option<&str>, level: u8, nature: &str, family: &str) -> Account {
        Account {
            code: code.into(),
            parent: parent.map(Into::into),
            level,
            label_fr: code.into(),
            label_en: code.into(),
            nature: nature.into(),
            family: family.into(),
            cgnc_ref: None,
            driver: None,
            sort: 0,
        }
    }

    struct Fixture {
        entities: Vec<Entity>,
        bus: Vec<BusinessUnit>,
        settings: ProjectSettings,
    }

    impl Fixture {
        fn new() -> Self {
            let mut settings = ProjectSettings::default();
            for a in [
                account("61", None, 1, "CHARGE", "EXTERNAL"),
                account("613", Some("61"), 2, "CHARGE", "EXTERNAL"),
                account("6131", Some("613"), 3, "CHARGE", "EXTERNAL"),
                account("71", None, 1, "PRODUIT", "REVENUE"),
            ] {
                settings.put(SettingRecord::Account(a));
            }
            Self {
                entities: vec![entity("UA"), entity("HO")],
                bus: vec![
                    bu("SC", "UA", "SUPPORT"),
                    bu("MED", "UA", "PRODUCTIVE"),
                    bu("PHA", "UA", "PRODUCTIVE"),
                    bu("SIE", "HO", "SUPPORT"),
                ],
                settings,
            }
        }

        fn ctx(&self) -> Context<'_> {
            Context {
                entities: &self.entities,
                bus: &self.bus,
                settings: &self.settings,
            }
        }
    }

    #[test]
    fn accounts_respect_tree_rules() {
        let f = Fixture::new();
        let ctx = f.ctx();
        let check = |a: Account| ctx.validate(&SettingRecord::Account(a));
        assert_eq!(
            check(account("6132", Some("613"), 3, "CHARGE", "EXTERNAL")),
            Ok(())
        );
        assert_eq!(
            check(account("61311", Some("6131"), 4, "CHARGE", "EXTERNAL")),
            Err("validation.accountLevel")
        );
        assert_eq!(
            check(account("7111", Some("61"), 2, "PRODUIT", "REVENUE")),
            Err("validation.parentNature")
        );
        assert_eq!(
            check(account("6199", None, 1, "PRODUIT", "PERSONNEL")),
            Err("validation.familyNature")
        );
        assert_eq!(
            check(account("6199", Some("99"), 2, "CHARGE", "EXTERNAL")),
            Err("validation.unknownParent")
        );
        // Moving « 61 » under its own child « 613 »: a cycle.
        assert_eq!(
            check(account("61", Some("613"), 3, "CHARGE", "EXTERNAL")),
            Err("validation.parentCycle")
        );
        // Moving « 613 » (with a child) to level 3 would push 6131 to level 4.
        let mut f2 = Fixture::new();
        f2.settings.put(SettingRecord::Account(account(
            "612",
            Some("61"),
            2,
            "CHARGE",
            "EXTERNAL",
        )));
        assert_eq!(
            f2.ctx().validate(&SettingRecord::Account(account(
                "613",
                Some("612"),
                3,
                "CHARGE",
                "EXTERNAL"
            ))),
            Err("validation.accountLevel")
        );
    }

    #[test]
    fn fixed_allocation_shares_must_total_100_percent() {
        let f = Fixture::new();
        let mut key = AllocationKey {
            code: "K1".into(),
            name: "Services centraux".into(),
            method: "FIXED".into(),
            driver: None,
            source_bu: "SC".into(),
            targets: vec![
                AllocationTarget {
                    bu: "MED".into(),
                    share_bps: Some(6_000),
                },
                AllocationTarget {
                    bu: "PHA".into(),
                    share_bps: Some(3_999),
                },
            ],
            cascade_order: 1,
            active: true,
        };
        let ctx = f.ctx();
        assert_eq!(
            ctx.validate(&SettingRecord::AllocationKey(key.clone())),
            Err("validation.sharesTotal")
        );
        key.targets[1].share_bps = Some(4_000);
        assert_eq!(ctx.validate(&SettingRecord::AllocationKey(key.clone())), Ok(()));
        key.source_bu = "MED".into();
        assert_eq!(
            ctx.validate(&SettingRecord::AllocationKey(key)),
            Err("validation.sourceNotSupport")
        );
    }

    #[test]
    fn the_cascade_never_loops() {
        let mut f = Fixture::new();
        let first = AllocationKey {
            code: "HOLD".into(),
            name: "Siège".into(),
            method: "REVENUE".into(),
            driver: None,
            source_bu: "SIE".into(),
            targets: vec![
                AllocationTarget {
                    bu: "SC".into(),
                    share_bps: None,
                },
                AllocationTarget {
                    bu: "MED".into(),
                    share_bps: None,
                },
            ],
            cascade_order: 1,
            active: true,
        };
        f.settings.put(SettingRecord::AllocationKey(first));
        let second = AllocationKey {
            code: "SC".into(),
            name: "Services centraux".into(),
            method: "REVENUE".into(),
            driver: None,
            source_bu: "SC".into(),
            targets: vec![AllocationTarget {
                bu: "MED".into(),
                share_bps: None,
            }],
            cascade_order: 2,
            active: true,
        };
        assert_eq!(
            f.ctx().validate(&SettingRecord::AllocationKey(second.clone())),
            Ok(())
        );
        // SC allocated first, then the holding allocating to SC: a loop.
        let looped = AllocationKey {
            cascade_order: 1,
            ..second.clone()
        };
        let mut f2 = Fixture::new();
        f2.settings.put(SettingRecord::AllocationKey(AllocationKey {
            cascade_order: 2,
            ..f.settings.allocation_keys[0].clone()
        }));
        assert_eq!(
            f2.ctx().validate(&SettingRecord::AllocationKey(looped)),
            Err("validation.cascadeCycle")
        );
    }

    #[test]
    fn rates_axes_groups_and_ic_rules() {
        let f = Fixture::new();
        let ctx = f.ctx();
        let rate = |period: &str, value: &str| {
            ctx.validate(&SettingRecord::Rate(CurrencyRate {
                from: "EUR".into(),
                to: "MAD".into(),
                period: period.into(),
                rate_type: "AVG".into(),
                rate: value.into(),
            }))
        };
        assert_eq!(rate("2026-09", "10.85"), Ok(()));
        assert_eq!(rate("2026-13", "10.85"), Err("validation.period"));
        assert_eq!(rate("2026-09", "0"), Err("validation.rate"));
        let axis = Axis {
            code: "ACT".into(),
            name: "Activité".into(),
            values: vec![AxisValue {
                code: "CARE".into(),
                label: "Soins".into(),
            }],
            assignments: [("MED".to_owned(), "CARE".to_owned())].into(),
        };
        assert_eq!(ctx.validate(&SettingRecord::Axis(axis.clone())), Ok(()));
        let wrong = Axis {
            assignments: [("MED".to_owned(), "NOPE".to_owned())].into(),
            ..axis
        };
        assert_eq!(
            ctx.validate(&SettingRecord::Axis(wrong)),
            Err("validation.axisValues")
        );
        let group = EntityGroup {
            code: "POLE".into(),
            name: "Pôle".into(),
            members: vec!["UA".into(), "UA".into()],
        };
        assert_eq!(
            ctx.validate(&SettingRecord::Group(group)),
            Err("validation.members")
        );
        let ic = IcRule {
            entity: "UA".into(),
            account: "6131".into(),
            partner: Some("UA".into()),
        };
        assert_eq!(
            ctx.validate(&SettingRecord::IcRule(ic)),
            Err("validation.partner")
        );
    }

    #[test]
    fn used_records_cannot_be_deleted() {
        let f = Fixture::new();
        assert_eq!(
            f.ctx().can_delete(SettingKind::Account, "613"),
            Err("errors.inUse")
        );
        assert_eq!(f.ctx().can_delete(SettingKind::Account, "6131"), Ok(()));
    }

    #[test]
    fn at_most_three_axes() {
        let mut f = Fixture::new();
        for code in ["A1", "A2", "A3"] {
            f.settings.put(SettingRecord::Axis(Axis {
                code: code.into(),
                name: code.into(),
                values: vec![],
                assignments: Default::default(),
            }));
        }
        let fourth = Axis {
            code: "A4".into(),
            name: "A4".into(),
            values: vec![],
            assignments: Default::default(),
        };
        assert_eq!(
            f.ctx().validate(&SettingRecord::Axis(fourth)),
            Err("validation.maxAxes")
        );
    }
}
