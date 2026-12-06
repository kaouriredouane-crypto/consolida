//! Read-only shares (PRD §12): who may share, what is recorded and
//! journalled (never the code), and that the file opens only with its code.

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    ExportPage, ProjectService, ShareAccess, ShareAccessOutcome, ShareChannel, ShareFileRequest,
    ShareStartRequest, ShareStatus, ShareTunnelRequest,
};
use crate::share;
use crate::share::lan;

const T: i64 = 1_798_761_600_000;
const HOUR: i64 = 3_600_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn file_req(expires_ms: i64) -> ShareFileRequest {
    ShareFileRequest {
        title: "  Synthèse   COMEX ".into(),
        pages: vec![ExportPage::Summary, ExportPage::Pnl],
        views: 2,
        mask_names: true,
        expires_ms,
        snapshot: r#"{"v":1,"pages":[{"title":"Synthèse"}]}"#.into(),
    }
}

#[test]
fn a_file_share_is_sealed_recorded_and_journaled_without_its_code() {
    let mut s = demo_as("cg.groupe");
    let ctx = s
        .share_start(
            ShareStartRequest {
                pages: vec![ExportPage::Summary],
                mask_names: true,
            },
            T,
        )
        .unwrap();
    assert_eq!(ctx.author, ctx.aliases["cg.groupe"]);

    let res = s.share_file_create(file_req(T + 24 * HOUR), T).unwrap();
    assert_eq!(res.share.id, "S0001");
    assert_eq!(res.share.title, "Synthèse COMEX");
    assert_eq!(res.share.channel, ShareChannel::File);
    let opened = share::open_with_code(&res.envelope, &res.code, T + HOUR).unwrap();
    assert_eq!(opened, file_req(0).snapshot.as_bytes());
    assert_eq!(
        share::open_with_code(&res.envelope, &res.code, T + 24 * HOUR),
        Err(share::ShareError::Expired)
    );

    let journal = s.audit_page(0, 20, T).unwrap();
    let entry = journal
        .entries
        .iter()
        .find(|e| e.action == "SHARE_CREATE")
        .unwrap();
    assert_eq!(entry.object_id, "S0001");
    let after = entry.after.as_deref().unwrap_or_default();
    let compact: String = res.code.chars().filter(|c| *c != '-').collect();
    assert!(!after.contains(&res.code) && !after.contains(&compact));

    let second = s.share_file_create(file_req(T + 6 * 60_000), T + 1).unwrap();
    assert_eq!(second.share.id, "S0002");
    assert_ne!(second.code, res.code);
    // Seven minutes later (before the inactivity lock), the second has expired.
    let list = s.list_shares(T + 7 * 60_000).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].share.id, "S0002");
    assert_eq!(list[0].status, ShareStatus::Expired);
    assert_eq!(list[1].status, ShareStatus::Active);
}

#[test]
fn an_entity_controller_sees_only_its_own_shares() {
    let mut s = demo_as("cg.groupe");
    s.share_file_create(file_req(T + HOUR), T).unwrap();
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    assert!(s.list_shares(T).unwrap().is_empty());
    s.share_file_create(file_req(T + HOUR), T).unwrap();
    let mine = s.list_shares(T).unwrap();
    assert_eq!(mine.len(), 1);
    assert_eq!(mine[0].share.author, "ctrl.ua");
    s.lock(T);
    s.login("cg.groupe", DEMO_PASSWORD, T).unwrap();
    assert_eq!(s.list_shares(T).unwrap().len(), 2);
}

#[test]
fn direction_and_auditors_may_not_share() {
    for login in ["direction", "auditeur"] {
        let mut s = demo_as(login);
        assert_eq!(
            s.share_file_create(file_req(T + HOUR), T).unwrap_err().code,
            "FORBIDDEN"
        );
        assert_eq!(s.list_shares(T).unwrap_err().code, "FORBIDDEN");
    }
}

#[test]
fn bad_requests_are_refused() {
    let mut s = demo_as("cg.groupe");
    let cases = [
        (file_req(T + 60_000), "share.errors.expiry"),
        (file_req(T + 400 * 24 * HOUR), "share.errors.expiry"),
        (
            ShareFileRequest {
                snapshot: "not json".into(),
                ..file_req(T + HOUR)
            },
            "share.errors.snapshot",
        ),
        (
            ShareFileRequest {
                pages: vec![],
                ..file_req(T + HOUR)
            },
            "share.errors.pages",
        ),
        (
            ShareFileRequest {
                title: " ".into(),
                ..file_req(T + HOUR)
            },
            "share.errors.titleEmpty",
        ),
    ];
    for (req, key) in cases {
        assert_eq!(s.share_file_create(req, T).unwrap_err().message_key, key);
    }
    assert!(s.list_shares(T).unwrap().is_empty());
}

#[test]
fn a_network_share_gets_a_key_a_pin_and_a_token_none_of_which_is_stored() {
    let mut s = demo_as("cg.groupe");
    let res = s.share_lan_create(file_req(T + HOUR), T).unwrap();
    assert_eq!(res.share.channel, ShareChannel::Lan);
    assert!(lan::is_token(&res.token));
    assert_eq!(res.pin.len(), lan::PIN_LENGTH);
    assert!(lan::verify_pin(&res.pin, &res.pin_hash));
    let key = lan::parse_key(&res.key).unwrap();
    let opened = share::open_with_key(&res.envelope, &key, T + 1).unwrap();
    assert_eq!(opened, file_req(0).snapshot.as_bytes());

    let journal = s.audit_page(0, 20, T).unwrap();
    let all: String = journal
        .entries
        .iter()
        .map(|e| format!("{:?}{:?}", e.before, e.after))
        .collect();
    for secret in [&res.key, &res.pin, &res.token, &res.pin_hash.hash] {
        assert!(!all.contains(secret.as_str()));
    }
    let list = s.list_shares(T).unwrap();
    assert_eq!(list[0].status, ShareStatus::Active);
    let stored = format!("{:?}", list[0].share);
    assert!(!stored.contains(&res.key) && !stored.contains(&res.token));
}

#[test]
fn accesses_are_recorded_a_blocked_share_is_unblocked_and_a_revoked_one_stays_revoked() {
    let mut s = demo_as("cg.groupe");
    let id = s.share_lan_create(file_req(T + HOUR), T).unwrap().share.id;
    let wrong = |at_ms| ShareAccess {
        at_ms,
        ip: "192.168.1.31".into(),
        outcome: ShareAccessOutcome::WrongPin,
    };
    let five: Vec<_> = (0..5).map(|i| wrong(T + i)).collect();
    s.share_record_accesses(&id, &five, true, T + 10).unwrap();
    let view = &s.list_shares(T + 20).unwrap()[0];
    assert_eq!(view.status, ShareStatus::Blocked);
    assert_eq!(view.share.accesses.len(), 5);
    let journal = s.audit_page(0, 20, T + 20).unwrap();
    assert!(journal.entries.iter().any(|e| e.action == "SHARE_BLOCKED"));

    assert_eq!(s.share_unblock(&id, T + 30).unwrap().status, ShareStatus::Active);
    assert_eq!(s.share_revoke(&id, T + 40).unwrap().status, ShareStatus::Revoked);
    // Revoking twice changes nothing; the journal has one entry.
    s.share_revoke(&id, T + 50).unwrap();
    let journal = s.audit_page(0, 30, T + 60).unwrap();
    let revokes = journal
        .entries
        .iter()
        .filter(|e| e.action == "SHARE_REVOKE")
        .count();
    let unblocks = journal
        .entries
        .iter()
        .filter(|e| e.action == "SHARE_UNBLOCK")
        .count();
    assert_eq!((revokes, unblocks), (1, 1));

    // At most 500 accesses are kept, the newest.
    let many: Vec<_> = (0..600).map(|i| wrong(T + 100 + i)).collect();
    s.share_record_accesses(&id, &many, false, T + 70).unwrap();
    let kept = &s.list_shares(T + 80).unwrap()[0].share.accesses;
    assert_eq!(kept.len(), 500);
    assert_eq!(kept.last().map(|a| a.at_ms), Some(T + 699));

    // Recording is not activity: the idle lock still applies.
    s.share_record_accesses(&id, &[wrong(T)], false, T + 80 + 9 * 60_000)
        .unwrap();
    assert!(s
        .share_record_accesses(&id, &[wrong(T)], false, T + 80 + 11 * 60_000)
        .is_err());
}

#[test]
fn a_file_cannot_be_revoked_and_others_shares_are_out_of_reach() {
    let mut s = demo_as("cg.groupe");
    let file = s.share_file_create(file_req(T + HOUR), T).unwrap().share.id;
    assert_eq!(
        s.share_revoke(&file, T).unwrap_err().message_key,
        "share.errors.fileRevoke"
    );
    let lan_id = s.share_lan_create(file_req(T + HOUR), T).unwrap().share.id;
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    assert_eq!(s.share_revoke(&lan_id, T).unwrap_err().code, "NOT_FOUND");
    s.lock(T);
    s.login("direction", DEMO_PASSWORD, T).unwrap();
    assert_eq!(s.share_revoke(&lan_id, T).unwrap_err().code, "FORBIDDEN");
}

fn tunnel(enabled: bool, warning_accepted: bool) -> ShareTunnelRequest {
    ShareTunnelRequest {
        enabled,
        warning_accepted,
    }
}

#[test]
fn only_the_group_administrator_enables_the_tunnel_after_accepting_the_warning() {
    let mut s = demo_as("cg.groupe");
    let view = s.share_settings(T).unwrap();
    assert!(!view.tunnel_enabled && !view.can_manage);
    assert_eq!(
        s.share_set_tunnel(tunnel(true, true), T).unwrap_err().code,
        "FORBIDDEN"
    );
    // Disabled by default: no tunnel share.
    assert_eq!(
        s.share_tunnel_create(file_req(T + HOUR), T)
            .unwrap_err()
            .message_key,
        "share.errors.tunnelDisabled"
    );

    s.lock(T);
    s.login("admin", DEMO_PASSWORD, T).unwrap();
    assert!(s.share_settings(T).unwrap().can_manage);
    assert_eq!(
        s.share_set_tunnel(tunnel(true, false), T)
            .unwrap_err()
            .message_key,
        "share.errors.tunnelWarning"
    );
    let view = s.share_set_tunnel(tunnel(true, true), T).unwrap();
    assert!(view.tunnel_enabled);
    assert!(view.tunnel_changed_by.is_some() && view.tunnel_changed_at.is_some());
    // Enabling twice changes nothing; disabling needs no warning.
    s.share_set_tunnel(tunnel(true, true), T + 1).unwrap();
    assert!(
        !s.share_set_tunnel(tunnel(false, false), T + 2)
            .unwrap()
            .tunnel_enabled
    );
    s.share_set_tunnel(tunnel(true, true), T + 3).unwrap();
    let journal = s.audit_page(0, 30, T + 4).unwrap();
    let count = |action: &str| journal.entries.iter().filter(|e| e.action == action).count();
    assert_eq!(
        (count("SHARE_TUNNEL_ENABLE"), count("SHARE_TUNNEL_DISABLE")),
        (2, 1)
    );

    s.lock(T);
    s.login("cg.groupe", DEMO_PASSWORD, T).unwrap();
    assert!(s.share_settings(T).unwrap().tunnel_enabled);
}

#[test]
fn a_tunnel_share_lasts_24_hours_at_most_and_is_managed_like_a_network_share() {
    let mut s = demo_as("admin");
    s.share_set_tunnel(tunnel(true, true), T).unwrap();
    assert_eq!(
        s.share_tunnel_create(file_req(T + 24 * HOUR + 1), T)
            .unwrap_err()
            .message_key,
        "share.errors.tunnelExpiry"
    );
    let res = s.share_tunnel_create(file_req(T + 24 * HOUR), T).unwrap();
    assert_eq!(res.share.channel, ShareChannel::Tunnel);
    assert!(lan::verify_pin(&res.pin, &res.pin_hash));
    let key = lan::parse_key(&res.key).unwrap();
    assert!(share::open_with_key(&res.envelope, &key, T + 1).is_ok());
    let id = res.share.id;
    assert_eq!(s.share_revoke(&id, T + 10).unwrap().status, ShareStatus::Revoked);

    // Disabling the channel does not touch the shares already made.
    s.share_set_tunnel(tunnel(false, false), T + 20).unwrap();
    assert_eq!(s.list_shares(T + 30).unwrap()[0].share.id, id);
    // A role without the share right gets no tunnel share either.
    s.lock(T);
    s.login("direction", DEMO_PASSWORD, T).unwrap();
    assert_eq!(
        s.share_tunnel_create(file_req(T + HOUR), T).unwrap_err().code,
        "FORBIDDEN"
    );
}
