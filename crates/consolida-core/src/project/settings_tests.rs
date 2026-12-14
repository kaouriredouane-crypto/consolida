//! Reference data through the project service: permissions, audit,
//! integrity and templates (phase 1, part 2).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::settings::templates::ChartTemplate;
use super::settings::{Account, HoldingSettings, SettingKind, SettingRecord, Threshold};
use crate::audit;

const T: i64 = 1_798_761_600_000;

fn account(code: &str, parent: Option<&str>) -> SettingRecord {
    SettingRecord::Account(Account {
        code: code.into(),
        parent: parent.map(Into::into),
        level: 0, // derived by the core
        label_fr: "Nouveau poste".into(),
        label_en: "New account".into(),
        nature: "CHARGE".into(),
        family: "EXTERNAL".into(),
        cgnc_ref: Some("6131".into()),
        driver: None,
        sort: 999,
    })
}

#[test]
fn the_demo_contains_every_kind_of_reference_data() {
    let mut s = open_demo(T).unwrap();
    let view = s.settings(T).unwrap();
    assert!(view.can_edit);
    let st = &view.settings;
    assert!(st.accounts.len() >= 29);
    assert!(!st.mapping_rules.is_empty() && !st.rates.is_empty() && !st.drivers.is_empty());
    assert_eq!(st.thresholds[0].scope, "DEFAULT");
    assert_eq!(st.allocation_keys.len(), 2);
    assert_eq!(st.axes.len(), 1);
    assert_eq!(st.groups.len(), 2);
    assert!(s.status().meta.is_some_and(|m| m.setup_done));
}

#[test]
fn only_structure_managers_may_change_settings() {
    let mut s = open_demo(T).unwrap();
    for login in ["direction", "ctrl.ua", "auditeur"] {
        s.lock(T);
        s.login(login, DEMO_PASSWORD, T).unwrap();
        // Everyone signed in may read the reference data…
        assert!(!s.settings(T).unwrap().can_edit);
        // …but not change it; the refusal is journaled.
        let e = s.save_setting(account("6199", Some("61")), T).unwrap_err();
        assert_eq!(e.code, "FORBIDDEN", "{login}");
        let e = s.apply_chart_template(ChartTemplate::Clinic, T).unwrap_err();
        assert_eq!(e.code, "FORBIDDEN");
    }
    s.lock(T);
    s.login("cg.groupe", DEMO_PASSWORD, T).unwrap();
    s.save_setting(account("6199", Some("61")), T).unwrap();
    let entries = s.repository_mut().audit_all().unwrap();
    assert!(entries
        .iter()
        .any(|e| e.action == "DENIED" && e.user == "direction"));
    let created = entries
        .iter()
        .rev()
        .find(|e| e.action == "SETTING_CREATE")
        .unwrap();
    assert_eq!(
        (created.object_type.as_str(), created.object_id.as_str()),
        ("account", "6199")
    );
    assert!(audit::verify(&entries).intact);
}

#[test]
fn levels_are_derived_and_updates_keep_before_and_after() {
    let mut s = open_demo(T).unwrap();
    let saved = s.save_setting(account("6199", Some("61")), T).unwrap();
    assert!(matches!(&saved, SettingRecord::Account(a) if a.level == 2));
    let mut renamed = account("6199", Some("61"));
    if let SettingRecord::Account(a) = &mut renamed {
        a.label_fr = "Poste renommé".into();
    }
    s.save_setting(renamed, T).unwrap();
    let entries = s.repository_mut().audit_all().unwrap();
    let update = entries
        .iter()
        .rev()
        .find(|e| e.action == "SETTING_UPDATE")
        .unwrap();
    assert!(update
        .before
        .as_deref()
        .is_some_and(|b| b.contains("Nouveau poste")));
    assert!(update
        .after
        .as_deref()
        .is_some_and(|a| a.contains("Poste renommé")));
}

#[test]
fn used_records_cannot_be_deleted_and_free_ones_can() {
    let mut s = open_demo(T).unwrap();
    let e = s.delete_setting(SettingKind::Account, "6137", T).unwrap_err();
    assert_eq!(e.message_key, "errors.inUse");
    let e = s.delete_setting(SettingKind::Driver, "STUDENTS", T).unwrap_err();
    assert_eq!(e.message_key, "errors.inUse");
    s.delete_setting(SettingKind::Driver, "AREA", T).unwrap();
    assert!(!s
        .settings(T)
        .unwrap()
        .settings
        .drivers
        .iter()
        .any(|d| d.code == "AREA"));
    assert_eq!(
        s.delete_setting(SettingKind::Driver, "AREA", T).unwrap_err().code,
        "NOT_FOUND"
    );
}

#[test]
fn templates_add_missing_accounts_only() {
    let mut s = open_demo(T).unwrap();
    let report = s.apply_chart_template(ChartTemplate::CgncSimplified, T).unwrap();
    assert!(report.imported > 20);
    // Codes already in the demo chart (« 6131 »…) are kept as they are.
    let again = s.apply_chart_template(ChartTemplate::CgncSimplified, T).unwrap();
    assert_eq!(again.imported, 0);
    let st = s.settings(T).unwrap().settings;
    let rent = st.accounts.iter().find(|a| a.code == "6131").unwrap();
    assert_eq!(rent.label_fr, "Loyers");
}

#[test]
fn rules_get_an_id_and_preview_applies_them() {
    let mut s = open_demo(T).unwrap();
    let rule = SettingRecord::MappingRule(super::settings::MappingRule {
        id: String::new(),
        entity: "UA".into(),
        priority: 5,
        match_type: "PREFIX".into(),
        match_on: "CODE".into(),
        pattern: "6125*".into(),
        account: "6125".into(),
    });
    let saved = s.save_setting(rule, T).unwrap();
    assert_eq!(saved.key(), "UA-005");
    let preview = s
        .mapping_preview("UA", "612510;Fournitures\n711000;Scolarité\n617150;Salaires", T)
        .unwrap();
    assert_eq!(preview.lines[0].account.as_deref(), Some("6125"));
    assert_eq!(preview.lines[2].account.as_deref(), Some("6171"));
    assert_eq!((preview.mapped, preview.unmapped), (2, 1));
}

#[test]
fn pasted_rates_are_validated_line_by_line() {
    let mut s = open_demo(T).unwrap();
    let report = s
        .import_rates("De;Vers;Période;Type;Taux\nUSD;MAD;2026-10;AVG;9,9512\nUSD;MAD;2026-13;AVG;9.9\nUSD;MAD;2026-11;CLOSE", T)
        .unwrap();
    assert_eq!(report.imported, 1);
    assert_eq!(report.errors.len(), 2);
    assert_eq!(report.errors[0].line, 3);
    let st = s.settings(T).unwrap().settings;
    assert!(st.rates.iter().any(|r| r.from == "USD" && r.rate == "9.9512"));
}

#[test]
fn holding_settings_update_the_meta_and_redact_the_logo_in_the_journal() {
    let mut s = open_demo(T).unwrap();
    let logo = format!("data:image/png;base64,{}", "A".repeat(2_000));
    s.save_holding(
        HoldingSettings {
            holding_name: "Groupe Atlas".into(),
            currency: "MAD".into(),
            accent: Some("#7C3AED".into()),
            logo: Some(logo.clone()),
            idle_minutes: 15,
            unmapped_policy: "TO_CLASSIFY".into(),
        },
        T,
    )
    .unwrap();
    let meta = s.status().meta.unwrap();
    assert_eq!(meta.accent.as_deref(), Some("#7C3AED"));
    assert_eq!(meta.idle_minutes, 15);
    assert_eq!(s.settings(T).unwrap().holding.logo, Some(logo));
    let entries = s.repository_mut().audit_all().unwrap();
    let last = entries
        .iter()
        .rev()
        .find(|e| e.action == "HOLDING_UPDATE")
        .unwrap();
    assert!(last
        .after
        .as_deref()
        .is_some_and(|a| a.contains("octets") && !a.contains("AAAA")));
}

#[test]
fn invalid_records_are_refused_with_a_reason() {
    let mut s = open_demo(T).unwrap();
    let t = SettingRecord::Threshold(Threshold {
        scope: "ENTITY".into(),
        target: "XX".into(),
        pct_bps: 500,
        abs_cents: 0,
        logic: "AND".into(),
    });
    let e = s.save_setting(t, T).unwrap_err();
    assert_eq!(
        (e.code.as_str(), e.message_key.as_str()),
        ("INVALID_INPUT", "errors.unknownEntity")
    );
}

fn empty_project() -> super::service::ProjectService {
    let p = super::service::NewProject {
        holding_name: "H".into(),
        mode: super::model::ProjectMode::Full,
        currency: "MAD".into(),
        language: "fr".into(),
        admin_login: "admin".into(),
        admin_name: "Admin".into(),
        password: "Budget-Atlas-2027!".into(),
    };
    super::service::ProjectService::create(
        Box::new(super::memory::MemoryRepository::new()),
        p,
        crate::security::crypto::KdfParams::TEST,
        T,
    )
    .unwrap()
    .0
}

/// A mixed group (e.g. universities and a clinic) combines several
/// templates into its single group chart: every pair merges without losing
/// an account, and the merged tree stays valid.
#[test]
fn several_templates_merge_into_one_valid_chart() {
    use std::collections::BTreeSet;
    let all = [
        ChartTemplate::CgncSimplified,
        ChartTemplate::CgncComplete,
        ChartTemplate::HigherEducation,
        ChartTemplate::Clinic,
        ChartTemplate::GenericInternational,
    ];
    for a in all {
        for b in all {
            if a == b {
                continue;
            }
            let mut s = empty_project();
            s.apply_chart_template(a, T).unwrap();
            s.apply_chart_template(b, T).unwrap();
            let accounts = s.settings(T).unwrap().settings.accounts;
            let codes: BTreeSet<_> = accounts.iter().map(|x| x.code.clone()).collect();
            let expected: BTreeSet<_> = super::settings::templates::chart(a)
                .into_iter()
                .chain(super::settings::templates::chart(b))
                .map(|x| x.code)
                .collect();
            assert_eq!(codes, expected, "{a:?} + {b:?}: missing accounts");
            for x in &accounts {
                if let Some(p) = &x.parent {
                    let parent = accounts.iter().find(|y| &y.code == p).unwrap();
                    assert_eq!(parent.nature, x.nature, "{a:?} + {b:?}: {}", x.code);
                    assert_eq!(parent.level + 1, x.level, "{a:?} + {b:?}: {}", x.code);
                }
            }
        }
    }
}

#[test]
fn setup_assistant_is_completed_once() {
    let (mut s, _) = {
        let p = super::service::NewProject {
            holding_name: "H".into(),
            mode: super::model::ProjectMode::Full,
            currency: "MAD".into(),
            language: "fr".into(),
            admin_login: "admin".into(),
            admin_name: "Admin".into(),
            password: "Budget-Atlas-2027!".into(),
        };
        super::service::ProjectService::create(
            Box::new(super::memory::MemoryRepository::new()),
            p,
            crate::security::crypto::KdfParams::TEST,
            T,
        )
        .unwrap()
    };
    assert!(s.status().meta.is_some_and(|m| !m.setup_done));
    s.complete_setup(T).unwrap();
    s.complete_setup(T).unwrap();
    assert!(s.status().meta.is_some_and(|m| m.setup_done));
    let done = s.repository_mut().audit_all().unwrap();
    assert_eq!(done.iter().filter(|e| e.action == "SETUP_DONE").count(), 1);
}
