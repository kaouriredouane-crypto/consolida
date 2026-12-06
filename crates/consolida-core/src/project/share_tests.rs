//! Read-only shares (PRD §12): who may share, what is recorded and
//! journalled (never the code), and that the file opens only with its code.

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    ExportPage, ProjectService, ShareChannel, ShareFileRequest, ShareStartRequest, ShareStatus,
};
use crate::share;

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
