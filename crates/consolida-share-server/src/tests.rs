//! Acceptance criteria of the local network channel (PLAN phase 8):
//! without a PIN nothing is served; after 5 wrong PINs access is blocked;
//! an expired or revoked link answers « Lien expiré »; every attempt is
//! journalled.

use std::sync::atomic::{AtomicI64, Ordering};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode};
use consolida_core::share::lan::{generate_key, generate_token, hash_pin};
use consolida_core::share::{open_with_key, seal_with_key};
use http_body_util::BodyExt;
use tower::ServiceExt;

use super::*;

const T0: i64 = 1_798_761_600_000;
const HOUR: i64 = 3_600_000;
const PIN: &str = "481592";
const VIEWER: &str = "<!doctype html><title>viewer</title>";

struct Fixture {
    hub: Hub,
    now: Arc<AtomicI64>,
    token: String,
    key: [u8; 32],
}

fn fixture() -> Fixture {
    let now = Arc::new(AtomicI64::new(T0));
    let clock = now.clone();
    let hub = Hub::with_clock(VIEWER, Arc::new(move || clock.load(Ordering::SeqCst)));
    let key = generate_key().unwrap();
    let token = generate_token().unwrap();
    hub.add(ServedShare {
        id: "S0001".into(),
        token: token.clone(),
        envelope: seal_with_key(br#"{"v":1}"#, &key, T0, T0 + HOUR).unwrap(),
        pin_hash: hash_pin(PIN).unwrap(),
        expires_ms: T0 + HOUR,
    });
    Fixture {
        hub,
        now,
        token,
        key: *key,
    }
}

async fn call(hub: &Hub, method: &str, uri: &str, body: &str) -> (StatusCode, String, Response) {
    let app = router(hub.clone()).layer(MockConnectInfo(SocketAddr::from(([192, 168, 1, 31], 50000))));
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    (status, text, Response::from_parts(parts, Body::empty()))
}

fn pin(p: &str) -> String {
    format!(r#"{{"pin":"{p}"}}"#)
}

#[tokio::test]
async fn the_viewer_carries_no_data_and_the_snapshot_needs_the_pin() {
    let f = fixture();
    let (status, page, response) = call(&f.hub, "GET", &format!("/s/{}", f.token), "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page, VIEWER);
    let csp = response.headers()[header::CONTENT_SECURITY_POLICY]
        .to_str()
        .unwrap();
    assert!(csp.contains("connect-src 'self'") && csp.contains("default-src 'none'"));
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    assert_eq!(response.headers()[header::REFERRER_POLICY], "no-referrer");

    let (status, info, _) = call(&f.hub, "GET", &format!("/s/{}/info", f.token), "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(info.contains("ACTIVE") && !info.contains("CSHARE"));

    let open = format!("/s/{}/open", f.token);
    let (status, _, _) = call(&f.hub, "POST", &open, "{}").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, body, _) = call(&f.hub, "POST", &open, &pin("000111")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.contains(r#""remaining":4"#) && !body.contains("CSHARE"));

    let (status, envelope, _) = call(&f.hub, "POST", &open, &pin(PIN)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(open_with_key(&envelope, &f.key, T0).unwrap(), br#"{"v":1}"#);

    let reports = f.hub.drain_accesses();
    assert_eq!(reports.len(), 1);
    let outcomes: Vec<_> = reports[0].accesses.iter().map(|a| a.outcome).collect();
    assert_eq!(
        outcomes,
        [ShareAccessOutcome::WrongPin, ShareAccessOutcome::Opened]
    );
    assert_eq!(reports[0].accesses[0].ip, "192.168.1.31");
    assert!(!reports[0].blocked);
    assert!(f.hub.drain_accesses().is_empty());
}

#[tokio::test]
async fn five_wrong_pins_block_the_share_for_everyone_until_unblocked() {
    let f = fixture();
    let open = format!("/s/{}/open", f.token);
    for left in (1..5).rev() {
        let (status, body, _) = call(&f.hub, "POST", &open, &pin("111222")).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(body.contains(&format!(r#""remaining":{left}"#)));
    }
    let (status, _, _) = call(&f.hub, "POST", &open, &pin("111222")).await;
    assert_eq!(status, StatusCode::LOCKED);
    // Even the right PIN is refused now.
    let (status, body, _) = call(&f.hub, "POST", &open, &pin(PIN)).await;
    assert_eq!(status, StatusCode::LOCKED);
    assert!(!body.contains("CSHARE"));
    let (_, info, _) = call(&f.hub, "GET", &format!("/s/{}/info", f.token), "").await;
    assert!(info.contains("BLOCKED"));

    let reports = f.hub.drain_accesses();
    assert!(reports[0].blocked);
    assert_eq!(reports[0].accesses.len(), 6);
    assert_eq!(
        reports[0].accesses.last().map(|a| a.outcome),
        Some(ShareAccessOutcome::Blocked)
    );

    assert!(f.hub.unblock("S0001"));
    let (status, _, _) = call(&f.hub, "POST", &open, &pin(PIN)).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn expired_revoked_and_unknown_links_answer_link_expired() {
    let f = fixture();
    let page = format!("/s/{}", f.token);
    let open = format!("/s/{}/open", f.token);

    f.now.store(T0 + HOUR, Ordering::SeqCst);
    let (status, body, _) = call(&f.hub, "GET", &page, "").await;
    assert_eq!(status, StatusCode::GONE);
    assert!(body.contains("Lien expiré"));
    let (status, _, _) = call(&f.hub, "POST", &open, &pin(PIN)).await;
    assert_eq!(status, StatusCode::GONE);
    assert!(!f.hub.any_live());

    f.now.store(T0, Ordering::SeqCst);
    assert!(f.hub.serves("S0001"));
    assert!(f.hub.revoke("S0001"));
    assert!(!f.hub.serves("S0001"));
    let (status, body, _) = call(&f.hub, "GET", &page, "").await;
    assert_eq!(status, StatusCode::GONE);
    assert!(body.contains("Lien expiré"));
    let (status, _, _) = call(&f.hub, "GET", &format!("{page}/info"), "").await;
    assert_eq!(status, StatusCode::GONE);
    let (status, _, _) = call(&f.hub, "POST", &open, &pin(PIN)).await;
    assert_eq!(status, StatusCode::GONE);

    for uri in [
        "/",
        "/s/unknown",
        "/s/../../etc/passwd",
        "/s/AAAAAAAAAAAAAAAAAAAAAA",
    ] {
        let (status, body, _) = call(&f.hub, "GET", uri, "").await;
        assert!(
            status == StatusCode::NOT_FOUND || status == StatusCode::GONE,
            "{uri}"
        );
        assert!(!body.contains("viewer"));
    }
    // Nothing left to report: the revoked share is forgotten.
    assert!(f.hub.drain_accesses().is_empty());
    assert!(!f.hub.serves("S0001"));
}

#[tokio::test]
async fn large_bodies_are_refused() {
    let f = fixture();
    let open = format!("/s/{}/open", f.token);
    let (status, _, _) = call(&f.hub, "POST", &open, &pin(&"1".repeat(1000))).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(f.hub.drain_accesses().is_empty());
}

#[tokio::test]
async fn unrecorded_accesses_are_kept_for_later() {
    let f = fixture();
    let open = format!("/s/{}/open", f.token);
    call(&f.hub, "POST", &open, &pin("111222")).await;
    let reports = f.hub.drain_accesses();
    f.hub.restore(reports);
    call(&f.hub, "POST", &open, &pin(PIN)).await;
    let reports = f.hub.drain_accesses();
    assert_eq!(reports[0].accesses.len(), 2);
    assert_eq!(reports[0].accesses[0].outcome, ShareAccessOutcome::WrongPin);
}

#[tokio::test]
async fn the_server_listens_on_the_given_address_and_stops() {
    let f = fixture();
    let server = start(f.hub.clone(), IpAddr::from([127, 0, 0, 1])).await.unwrap();
    let addr = server.addr;
    assert_ne!(addr.port(), 0);
    let url = share_url(addr, &f.token, "KEY");
    assert!(url.ends_with("#k=KEY") && url.starts_with("http://127.0.0.1:"));

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    let request = format!(
        "GET /s/{}/info HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n",
        f.token
    );
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).await.unwrap();
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");

    server.stop();
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(tokio::net::TcpStream::connect(addr).await.is_err());
}
