//! Customer accounts through the service (v1.8.0).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    DunningAction, DunningSaveRequest, ProjectService, ProvisionGridRequest, ProvisionRuleRequest,
    ReceivableSourceKind, ReceivablesDeleteRequest, ReceivablesRequest, StageRequest,
};
use crate::import::table::TableKind;
use crate::receivables::follow::{DunningLevel, ProvisionRule, DEFAULT_GRID};

const T: i64 = 1_798_761_600_000;

fn req(entity: Option<&str>) -> ReceivablesRequest {
    ReceivablesRequest {
        version: "R2027".into(),
        period: None,
        entity: entity.map(Into::into),
    }
}

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn stage(s: &mut ProjectService, rows: &[&[&str]]) {
    s.stage_import(
        StageRequest {
            file_name: "clients.xlsx".into(),
            file_sha256: "cd".repeat(32),
            sheet: "Clients".into(),
            rows: rows
                .iter()
                .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
                .collect(),
        },
        T,
    )
    .unwrap();
}

#[test]
fn the_demo_ledgers_reconcile_with_the_balance_and_the_clinic_shows_a_gap() {
    let mut s = open_demo(T).unwrap();
    let v = s.receivables(req(None), T).unwrap();
    assert_eq!(v.period.as_deref(), Some("2027-03"));
    assert_eq!(v.closing.as_deref(), Some("2027-03-31"));
    let ua = v.entities.iter().find(|e| e.entity == "UA").unwrap();
    assert_eq!(ua.source, Some(ReceivableSourceKind::Ledger));
    assert!(ua.balance > 0);
    assert_eq!(ua.gap, 0);
    assert_eq!(ua.amounts.total, ua.balance);
    assert!(ua.amounts.dso.is_some());
    assert!(ua.names_visible);
    let cc = v.entities.iter().find(|e| e.entity == "CC").unwrap();
    assert_eq!(cc.source, Some(ReceivableSourceKind::Aged));
    assert_eq!(cc.gap, cc.balance / 50);
    assert_eq!(cc.amounts.dso, None);
    let ho = v.entities.iter().find(|e| e.entity == "HO").unwrap();
    assert_eq!(ho.source, None);
    assert!(v.warnings.iter().any(|w| w.key == "receivableGaps"));
    // Totals: Σ entities = group, Σ buckets + credit = total.
    let sum: i64 = v.entities.iter().map(|e| e.amounts.total).sum();
    assert_eq!(v.total.total, sum);
    assert_eq!(
        v.total.buckets.iter().sum::<i64>() + v.total.credit,
        v.total.total
    );
    assert_eq!(v.total.over90, v.total.buckets[4..].iter().sum::<i64>());
    assert_eq!(v.gap, v.entities.iter().map(|e| e.gap).sum::<i64>());
    assert_eq!(v.gap, cc.gap);
    assert_eq!(v.total.debit + v.total.credit, v.total.total);
    assert_eq!(v.customers.len(), 36);
    assert!(v
        .customers
        .windows(2)
        .all(|w| w[0].amounts.total >= w[1].amounts.total));
    assert!(v.customers[0].name.is_some());
    assert!(v.top_share_bps.is_some_and(|b| b > 0 && b < 10_000));
    assert_eq!(v.trend.len(), 12);
    assert_eq!(v.trend.last().map(|p| p.total), Some(v.total.total));
    // Two ledgers, and the clinic's aged balance at each month end of R2027.
    assert_eq!(v.sources.len(), 2 + 7);
}

#[test]
fn names_are_masked_for_the_roles_without_the_salary_right() {
    let mut d = demo_as("direction");
    let v = d.receivables(req(None), T).unwrap();
    assert!(!v.customers.is_empty());
    assert!(v.customers.iter().all(|c| c.name.is_none()));
    assert!(v.entities.iter().all(|e| !e.names_visible && !e.can_edit));
    let mut c = demo_as("ctrl.ua");
    let v = c.receivables(req(None), T).unwrap();
    assert!(v.entities.iter().all(|e| e.entity == "UA"));
    assert!(v.customers.iter().all(|c| c.name.is_none()));
    assert!(c.receivables(req(Some("UB")), T).is_err());
}

#[test]
fn a_ledger_import_replaces_the_entity_ledger_and_can_be_deleted() {
    let mut s = open_demo(T).unwrap();
    stage(
        &mut s,
        &[
            &[
                "Entité",
                "Code client",
                "Nom du client",
                "N° pièce",
                "Date pièce",
                "Échéance",
                "Montant",
                "Lettrage",
            ],
            &[
                "UA",
                "E100",
                "Étudiant test",
                "FA-1",
                "01/02/2027",
                "28/02/2027",
                "10 000,00",
                "",
            ],
            &[
                "UA",
                "E100",
                "Étudiant test",
                "RG-1",
                "15/03/2027",
                "",
                "-4 000,00",
                "",
            ],
        ],
    );
    let cfg = s.analyze_table(TableKind::Receivables, T).unwrap();
    let check = s.check_table(&cfg, T).unwrap();
    assert_eq!((check.updated, check.errors), (2, 0), "{:?}", check.rows);
    let done = s.commit_table(&cfg, T).unwrap();
    assert_eq!(done.batch.kind, "RECEIVABLES");
    let v = s.receivables(req(Some("UA")), T).unwrap();
    let ua = &v.entities[0];
    assert_eq!(ua.amounts.total, 600_000);
    assert_eq!(ua.amounts.buckets[2], 600_000);
    assert_eq!(ua.batch, Some(done.batch.id));
    assert_eq!(v.customers[0].name.as_deref(), Some("Étudiant test"));
    assert_eq!(ua.gap, ua.balance - 600_000);

    s.receivables_delete(
        ReceivablesDeleteRequest {
            entity: "UA".into(),
            kind: ReceivableSourceKind::Ledger,
            date: None,
        },
        T,
    )
    .unwrap();
    let v = s.receivables(req(Some("UA")), T).unwrap();
    assert_eq!(v.entities[0].source, None);
    assert!(v.warnings.iter().any(|w| w.key == "noReceivables"));
}

#[test]
fn an_aged_balance_import_and_the_rights() {
    let mut c = demo_as("ctrl.ua");
    stage(
        &mut c,
        &[
            &[
                "Entité",
                "Client",
                "Date d'arrêté",
                "Non échu",
                "1-30 jours",
                "> 360",
                "Total",
            ],
            &["UA", "E1", "31/03/2027", "100", "50", "10", "160"],
            &["UB", "E2", "31/03/2027", "100", "", "", "100"],
        ],
    );
    let cfg = c.analyze_table(TableKind::AgedReceivables, T).unwrap();
    let check = c.check_table(&cfg, T).unwrap();
    assert_eq!(check.errors, 1);
    assert_eq!(check.rows[0].error.as_deref(), Some("import.issues.outOfScope"));

    let mut d = demo_as("direction");
    assert!(d.analyze_table(TableKind::AgedReceivables, T).is_err());
    assert!(d
        .receivables_delete(
            ReceivablesDeleteRequest {
                entity: "CC".into(),
                kind: ReceivableSourceKind::Aged,
                date: Some("2027-03-31".into()),
            },
            T,
        )
        .is_err());
}

/// Audit actions, read as the group administrator.
fn actions(s: &mut ProjectService) -> Vec<String> {
    s.lock(T);
    s.login("admin", DEMO_PASSWORD, T).unwrap();
    s.audit_page(0, 30, T)
        .unwrap()
        .entries
        .into_iter()
        .map(|e| e.action)
        .collect()
}

#[test]
fn the_demo_provisions_follow_the_grid_and_the_customer_rules() {
    let mut s = open_demo(T).unwrap();
    let v = s.receivables(req(None), T).unwrap();
    let p = &v.provision;
    assert_eq!(p.grid, DEFAULT_GRID.to_vec());
    assert!(p.can_edit_grid);
    // No 3942 account in the demo: the whole proposal is an allowance.
    assert_eq!(p.booked, 0);
    assert_eq!(p.adjustment, p.proposed);
    assert!(p.proposed > 0);
    assert_eq!(p.proposed, p.entities.iter().map(|e| e.proposed).sum::<i64>());
    assert_eq!(p.base, p.entities.iter().map(|e| e.base).sum::<i64>());
    for e in &p.entities {
        assert_eq!(e.adjustment, e.proposed - e.booked);
    }
    let excluded = p
        .customers
        .iter()
        .find(|c| c.entity == "UA" && c.customer == "C003")
        .unwrap();
    assert_eq!(excluded.rule, Some(ProvisionRule::Exclude));
    assert_eq!(excluded.proposed, 0);
    let forced = p
        .customers
        .iter()
        .find(|c| c.entity == "CC" && c.customer == "C001")
        .unwrap();
    assert_eq!(forced.rule, Some(ProvisionRule::Rate(5_000)));
    assert_eq!(forced.proposed, (forced.base + 1) / 2);
    assert!(forced.base < forced.debit);
    assert!(p.customers.windows(2).all(|w| w[0].proposed >= w[1].proposed));

    let d = &v.dunning;
    let ua1 = d
        .iter()
        .find(|r| r.entity == "UA" && r.customer == "C001")
        .unwrap();
    assert_eq!(ua1.last.as_ref().map(|a| a.level), Some(DunningLevel::Second));
    assert!(d.iter().all(|r| r.proposed.is_some() || r.last.is_some()));
    assert!(d.iter().all(|r| r.behind
        == r.proposed
            .is_some_and(|l| r.last.as_ref().is_none_or(|a| a.level < l))));
}

#[test]
fn the_grid_is_reserved_to_the_group_roles_and_validated() {
    let mut c = demo_as("ctrl.ua");
    let v = c.receivables(req(None), T).unwrap();
    assert!(!v.provision.can_edit_grid);
    let e = c
        .provision_grid_save(
            ProvisionGridRequest {
                grid: vec![0, 0, 0, 0, 0, 0, 10_000],
            },
            T,
        )
        .unwrap_err();
    assert_eq!(e.code, "FORBIDDEN");

    let mut s = demo_as("admin");
    let before = s.receivables(req(None), T).unwrap().provision.proposed;
    for bad in [
        vec![0; 6],
        vec![0, 0, 0, 0, 5_000, 2_500, 10_000],
        vec![0, 0, 0, 0, 0, 0, 10_001],
    ] {
        let e = s
            .provision_grid_save(ProvisionGridRequest { grid: bad }, T)
            .unwrap_err();
        assert_eq!(e.message_key, "receivables.errors.grid");
    }
    s.provision_grid_save(
        ProvisionGridRequest {
            grid: vec![0, 0, 0, 0, 10_000, 10_000, 10_000],
        },
        T,
    )
    .unwrap();
    let after = s.receivables(req(None), T).unwrap().provision;
    assert_eq!(after.grid[4], 10_000);
    assert!(after.proposed > before);
    assert!(actions(&mut s).contains(&"RECEIVABLE_GRID".to_owned()));
}

#[test]
fn a_customer_rule_needs_a_reason_and_can_be_removed() {
    let mut s = demo_as("ctrl.ua");
    let rule = |rule, reason: &str| ProvisionRuleRequest {
        entity: "UA".into(),
        customer: "C001".into(),
        rule,
        reason: reason.into(),
    };
    let e = s
        .provision_rule_save(rule(Some(ProvisionRule::Exclude), " "), T)
        .unwrap_err();
    assert_eq!(e.message_key, "receivables.errors.reason");
    let e = s
        .provision_rule_save(rule(Some(ProvisionRule::Rate(10_001)), "Litige"), T)
        .unwrap_err();
    assert_eq!(e.message_key, "receivables.errors.rate");
    s.provision_rule_save(rule(Some(ProvisionRule::Rate(10_000)), "Client en faillite"), T)
        .unwrap();
    let v = s.receivables(req(None), T).unwrap();
    let c = v
        .provision
        .customers
        .iter()
        .find(|c| c.entity == "UA" && c.customer == "C001")
        .unwrap();
    assert_eq!(c.proposed, c.base);
    assert_eq!(c.reason.as_deref(), Some("Client en faillite"));
    assert!(c.can_edit);
    s.provision_rule_save(rule(None, ""), T).unwrap();
    assert_eq!(
        s.provision_rule_save(rule(None, ""), T).unwrap_err().code,
        "NOT_FOUND"
    );
    // Out of scope.
    let e = s
        .provision_rule_save(
            ProvisionRuleRequest {
                entity: "CC".into(),
                customer: "C001".into(),
                rule: Some(ProvisionRule::Exclude),
                reason: "x".into(),
            },
            T,
        )
        .unwrap_err();
    assert_eq!(e.code, "FORBIDDEN");
    assert!(actions(&mut s).contains(&"RECEIVABLE_RULE".to_owned()));
}

#[test]
fn a_reminder_is_recorded_validated_and_cleared() {
    let mut s = demo_as("ctrl.ua");
    let save = |date: &str, comment: &str| DunningSaveRequest {
        entity: "UA".into(),
        customer: "C001".into(),
        action: Some(DunningAction {
            level: DunningLevel::Notice,
            date: date.into(),
            comment: comment.into(),
        }),
    };
    let e = s.dunning_save(save("2027-02-30", ""), T).unwrap_err();
    assert_eq!(e.message_key, "receivables.errors.dunningDate");
    let e = s
        .dunning_save(save("2027-04-01", &"x".repeat(501)), T)
        .unwrap_err();
    assert_eq!(e.message_key, "receivables.errors.comment");
    s.dunning_save(save("2027-04-01", "Mise en demeure envoyée"), T)
        .unwrap();
    let v = s.receivables(req(None), T).unwrap();
    let r = v
        .dunning
        .iter()
        .find(|r| r.entity == "UA" && r.customer == "C001")
        .unwrap();
    assert_eq!(r.last.as_ref().map(|a| a.level), Some(DunningLevel::Notice));
    assert!(!r.behind);
    s.dunning_save(
        DunningSaveRequest {
            entity: "UA".into(),
            customer: "C001".into(),
            action: None,
        },
        T,
    )
    .unwrap();
    let v = s.receivables(req(None), T).unwrap();
    let r = v
        .dunning
        .iter()
        .find(|r| r.entity == "UA" && r.customer == "C001");
    assert!(r.is_none_or(|r| r.last.is_none()));
    assert!(actions(&mut s).contains(&"RECEIVABLE_DUNNING".to_owned()));

    let mut d = demo_as("direction");
    assert_eq!(
        d.dunning_save(save("2027-04-01", ""), T).unwrap_err().code,
        "FORBIDDEN"
    );
}

/// Group kept in euros: the customer figures of the dirham entities are
/// converted at the closing rate (v2.1.0), and stay reconciled.
fn in_euros(s: &mut ProjectService, rate: Option<&str>) {
    use super::settings::{CurrencyRate, HoldingSettings, SettingRecord};
    let h = s.settings(T).unwrap().holding;
    s.save_holding(
        HoldingSettings {
            currency: "EUR".into(),
            ..h
        },
        T,
    )
    .unwrap();
    if let Some(rate) = rate {
        s.save_setting(
            SettingRecord::Rate(CurrencyRate {
                from: "MAD".into(),
                to: "EUR".into(),
                period: "2026-01".into(),
                rate_type: "CLOSE".into(),
                rate: rate.into(),
            }),
            T,
        )
        .unwrap();
    }
}

#[test]
fn another_currency_is_converted_at_the_closing_rate() {
    let mut s = open_demo(T).unwrap();
    let mad = s.receivables(req(None), T).unwrap();
    in_euros(&mut s, Some("0.1"));
    let v = s.receivables(req(None), T).unwrap();
    assert_eq!(v.currency, "EUR");
    let ua =
        |v: &super::service::ReceivablesView| v.entities.iter().find(|e| e.entity == "UA").cloned().unwrap();
    let (before, after) = (ua(&mad), ua(&v));
    // Each amount is converted on its own: at most a cent apart per line.
    let lines = i64::from(before.customers) * 6;
    assert!((after.amounts.total * 10 - before.amounts.total).abs() <= lines * 10);
    assert_eq!(
        after.amounts.total,
        after.amounts.buckets.iter().sum::<i64>() + after.amounts.credit
    );
    // Still reconciled with the converted balance, to a few cents.
    assert!(after.gap.abs() <= lines);
    assert!(v
        .warnings
        .iter()
        .any(|w| w.key == "receivablesCurrency" && w.value == "UA"));
    let sum: i64 = v.entities.iter().map(|e| e.amounts.total).sum();
    assert_eq!(v.total.total, sum);
}

#[test]
fn without_a_closing_rate_the_customer_figures_are_left_out() {
    let mut s = open_demo(T).unwrap();
    in_euros(&mut s, None);
    let v = s.receivables(req(None), T).unwrap();
    assert!(v.entities.iter().all(|e| e.source.is_none()));
    assert!(v.warnings.iter().any(|w| w.key == "receivablesRateMissing"));
    assert_eq!(v.total.total, 0);
}
