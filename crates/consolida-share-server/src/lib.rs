//! Read-only share server of Consolida on the local network (PRD §12,
//! channel 1; ARCHITECTURE §8). Started on demand by the desktop shell.
//!
//! It serves, for each share, the viewer page at `/s/<token>` and the
//! sealed snapshot, but only after a valid PIN:
//!
//! | Request | Answer |
//! |---|---|
//! | `GET /s/<token>` | the viewer (no data), or the « Lien expiré » page (410) |
//! | `GET /s/<token>/info` | `{state, expires}`; 410 once expired or revoked |
//! | `POST /s/<token>/open` `{"pin":"…"}` | the sealed snapshot; 401 with the attempts left; 423 when blocked |
//!
//! The key of the snapshot is in the fragment of the link, which browsers
//! never send: the server cannot read what it serves. After
//! [`MAX_PIN_FAILURES`] wrong PINs the share is blocked for everyone until
//! its author unblocks it (decision of 06/12/2026). Every PIN attempt is
//! journalled (date, address, outcome) and handed to the project by
//! [`Hub::drain_accesses`].

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod network;
mod pages;
pub mod tunnel;

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use consolida_core::project::service::{ShareAccess, ShareAccessOutcome};
use consolida_core::share::lan::{is_token, verify_pin, PinHash, MAX_PIN_FAILURES};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::oneshot;

/// Largest body of a PIN request.
const MAX_BODY: usize = 256;
/// Accesses kept in memory per share until the project records them.
const MAX_PENDING: usize = 500;

/// A share handed to the server by the desktop shell.
#[derive(Debug, Clone)]
pub struct ServedShare {
    /// Identifier in the project (`S0001`).
    pub id: String,
    pub token: String,
    /// Sealed snapshot (`CSHARE1.…`, kdf `KEY`).
    pub envelope: String,
    pub pin_hash: PinHash,
    pub expires_ms: i64,
    /// Served through the Internet tunnel (v0.9.2) rather than on the
    /// local network: each server only answers for the shares of its own
    /// channel.
    pub tunnel: bool,
}

/// Accesses of one share not yet recorded in the project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessReport {
    pub id: String,
    pub accesses: Vec<ShareAccess>,
    pub blocked: bool,
}

#[derive(Debug)]
struct Entry {
    share: ServedShare,
    revoked: bool,
    failures: u32,
    /// PIN checks under way (counted against the limit).
    checking: u32,
    blocked: bool,
    pending: Vec<ShareAccess>,
    /// The blocking is not yet recorded in the project.
    blocked_unreported: bool,
}

impl Entry {
    fn live(&self, now_ms: i64) -> bool {
        !self.revoked && now_ms < self.share.expires_ms
    }

    fn log(&mut self, at_ms: i64, ip: IpAddr, outcome: ShareAccessOutcome) {
        if self.pending.len() >= MAX_PENDING {
            self.pending.remove(0);
        }
        self.pending.push(ShareAccess {
            at_ms,
            ip: ip.to_string(),
            outcome,
        });
    }
}

type Clock = Arc<dyn Fn() -> i64 + Send + Sync>;

struct HubState {
    viewer: Bytes,
    shares: HashMap<String, Entry>,
}

/// Shares being served, shared between the server and the desktop shell.
#[derive(Clone)]
pub struct Hub {
    state: Arc<Mutex<HubState>>,
    clock: Clock,
}

fn system_now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

impl Hub {
    /// A hub serving `viewer_html` (the single-file share viewer).
    pub fn new(viewer_html: impl Into<Bytes>) -> Self {
        Self::with_clock(viewer_html, Arc::new(system_now_ms))
    }

    /// Same, with a given clock (tests).
    pub fn with_clock(viewer_html: impl Into<Bytes>, clock: Clock) -> Self {
        Self {
            state: Arc::new(Mutex::new(HubState {
                viewer: viewer_html.into(),
                shares: HashMap::new(),
            })),
            clock,
        }
    }

    fn lock(&self) -> MutexGuard<'_, HubState> {
        // A panic while holding the lock cannot leave the map half-written
        // (every update is a single assignment): keep serving.
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn now(&self) -> i64 {
        (self.clock)()
    }

    pub fn add(&self, share: ServedShare) {
        let token = share.token.clone();
        self.lock().shares.insert(
            token,
            Entry {
                share,
                revoked: false,
                failures: 0,
                checking: 0,
                blocked: false,
                pending: Vec::new(),
                blocked_unreported: false,
            },
        );
    }

    fn by_id<R>(&self, id: &str, f: impl FnOnce(&mut Entry) -> R) -> Option<R> {
        self.lock().shares.values_mut().find(|e| e.share.id == id).map(f)
    }

    /// Stops serving a share at once: its link answers « Lien expiré ».
    pub fn revoke(&self, id: &str) -> bool {
        self.by_id(id, |e| e.revoked = true).is_some()
    }

    /// Lets readers try their PIN again (the count starts from zero).
    pub fn unblock(&self, id: &str) -> bool {
        self.by_id(id, |e| {
            e.blocked = false;
            e.blocked_unreported = false;
            e.failures = 0;
        })
        .is_some()
    }

    /// Moves the expiry of a share (tests and fixtures only).
    pub fn set_expiry(&self, id: &str, expires_ms: i64) -> bool {
        self.by_id(id, |e| e.share.expires_ms = expires_ms).is_some()
    }

    /// Whether a share is being served (present, neither revoked nor expired).
    pub fn serves(&self, id: &str) -> bool {
        let now = self.now();
        self.by_id(id, |e| e.live(now)).unwrap_or(false)
    }

    /// Whether any share is still being served.
    pub fn any_live(&self) -> bool {
        let now = self.now();
        self.lock().shares.values().any(|e| e.live(now))
    }

    /// Forgets every share (project closed or another one opened).
    pub fn clear(&self) {
        self.lock().shares.clear();
    }

    /// Takes the accesses not yet recorded in the project.
    pub fn drain_accesses(&self) -> Vec<AccessReport> {
        let now = self.now();
        let mut state = self.lock();
        let mut reports = Vec::new();
        for e in state.shares.values_mut() {
            if e.pending.is_empty() && !e.blocked_unreported {
                continue;
            }
            reports.push(AccessReport {
                id: e.share.id.clone(),
                accesses: std::mem::take(&mut e.pending),
                blocked: std::mem::take(&mut e.blocked_unreported),
            });
        }
        // Expired or revoked shares with nothing left to report are dropped.
        state
            .shares
            .retain(|_, e| e.live(now) || !e.pending.is_empty() || e.blocked_unreported);
        reports
    }

    /// Puts back accesses that could not be recorded (project locked).
    pub fn restore(&self, reports: Vec<AccessReport>) {
        let mut state = self.lock();
        for report in reports {
            if let Some(e) = state.shares.values_mut().find(|e| e.share.id == report.id) {
                let mut accesses = report.accesses;
                accesses.append(&mut e.pending);
                let excess = accesses.len().saturating_sub(MAX_PENDING);
                accesses.drain(..excess);
                e.pending = accesses;
                e.blocked_unreported |= report.blocked && e.blocked;
            }
        }
    }
}

/// Security headers of every answer: nothing cached, framed, sniffed or
/// referred; pages may only call back their own server.
fn harden(mut response: Response, html: bool) -> Response {
    let h = response.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    if html {
        h.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(
                "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; \
                 img-src data:; font-src data:; connect-src 'self'; base-uri 'none'; \
                 form-action 'none'; frame-ancestors 'none'",
            ),
        );
    }
    response
}

fn html(status: StatusCode, body: Bytes) -> Response {
    let mut r = (status, body).into_response();
    r.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    harden(r, true)
}

fn json_answer(status: StatusCode, value: serde_json::Value) -> Response {
    harden((status, Json(value)).into_response(), false)
}

fn expired_page() -> Response {
    html(StatusCode::GONE, Bytes::from_static(pages::EXPIRED.as_bytes()))
}

fn not_found() -> Response {
    html(
        StatusCode::NOT_FOUND,
        Bytes::from_static(pages::EXPIRED.as_bytes()),
    )
}

/// What a server serves: the shares of the hub for its own channel.
#[derive(Clone)]
struct Ctx {
    hub: Hub,
    tunnel: bool,
}

/// Header set by Cloudflare with the address of the reader.
const CF_CONNECTING_IP: &str = "cf-connecting-ip";

impl Ctx {
    /// Entry of a token for this server's channel.
    fn entry<'a>(&self, state: &'a HubState, token: &str) -> Option<&'a Entry> {
        state
            .shares
            .get(token)
            .filter(|e| e.share.tunnel == self.tunnel && is_token(token))
    }

    /// Address of the reader. Behind the tunnel every request comes from
    /// the local `cloudflared`: the address given by Cloudflare is used
    /// then, and only then (a reader on the local network cannot forge it).
    fn reader_ip(&self, peer: SocketAddr, headers: &HeaderMap) -> IpAddr {
        if self.tunnel {
            let given = headers
                .get(CF_CONNECTING_IP)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<IpAddr>().ok());
            if let Some(ip) = given {
                return ip;
            }
        }
        peer.ip()
    }
}

async fn viewer(State(ctx): State<Ctx>, Path(token): Path<String>) -> Response {
    if !is_token(&token) {
        return not_found();
    }
    let hub = &ctx.hub;
    let now = hub.now();
    let state = hub.lock();
    match ctx.entry(&state, &token) {
        Some(e) if e.live(now) => html(StatusCode::OK, state.viewer.clone()),
        _ => expired_page(),
    }
}

async fn info(State(ctx): State<Ctx>, Path(token): Path<String>) -> Response {
    let hub = &ctx.hub;
    let now = hub.now();
    let state = hub.lock();
    match ctx.entry(&state, &token) {
        Some(e) if e.live(now) => json_answer(
            StatusCode::OK,
            json!({
                "state": if e.blocked { "BLOCKED" } else { "ACTIVE" },
                "expires": e.share.expires_ms,
            }),
        ),
        _ => json_answer(StatusCode::GONE, json!({ "state": "EXPIRED" })),
    }
}

#[derive(Deserialize)]
struct PinBody {
    pin: String,
}

async fn open(
    State(ctx): State<Ctx>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Path(token): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let hub = &ctx.hub;
    let gone = || json_answer(StatusCode::GONE, json!({ "state": "EXPIRED" }));
    let blocked = || json_answer(StatusCode::LOCKED, json!({ "state": "BLOCKED" }));
    if !is_token(&token) {
        return gone();
    }
    let Ok(PinBody { pin }) = serde_json::from_slice::<PinBody>(&body) else {
        return json_answer(StatusCode::BAD_REQUEST, json!({ "state": "BAD_REQUEST" }));
    };
    let ip = ctx.reader_ip(peer, &headers);
    // Reserve one attempt under the lock, check the PIN outside of it.
    let hash = {
        let now = hub.now();
        let mut state = hub.lock();
        let tunnel = ctx.tunnel;
        let Some(e) = state
            .shares
            .get_mut(&token)
            .filter(|e| e.live(now) && e.share.tunnel == tunnel)
        else {
            return gone();
        };
        if e.blocked || e.failures + e.checking >= MAX_PIN_FAILURES {
            e.log(now, ip, ShareAccessOutcome::Blocked);
            return blocked();
        }
        e.checking += 1;
        e.share.pin_hash.clone()
    };
    let ok = tokio::task::spawn_blocking(move || verify_pin(&pin, &hash))
        .await
        .unwrap_or(false);
    let now = hub.now();
    let mut state = hub.lock();
    let Some(e) = state.shares.get_mut(&token) else {
        return gone();
    };
    e.checking = e.checking.saturating_sub(1);
    if !e.live(now) {
        return gone();
    }
    if ok && !e.blocked {
        e.log(now, ip, ShareAccessOutcome::Opened);
        let mut r = (StatusCode::OK, e.share.envelope.clone()).into_response();
        r.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        );
        return harden(r, false);
    }
    if e.blocked {
        e.log(now, ip, ShareAccessOutcome::Blocked);
        return blocked();
    }
    e.failures += 1;
    e.log(now, ip, ShareAccessOutcome::WrongPin);
    if e.failures >= MAX_PIN_FAILURES {
        e.blocked = true;
        e.blocked_unreported = true;
        return blocked();
    }
    json_answer(
        StatusCode::UNAUTHORIZED,
        json!({ "state": "WRONG_PIN", "remaining": MAX_PIN_FAILURES - e.failures }),
    )
}

/// Routes of the share server on the local network.
pub fn router(hub: Hub) -> Router {
    routes(Ctx { hub, tunnel: false })
}

/// Routes of the share server behind the tunnel (shares of that channel
/// only; readers known by the address Cloudflare gives).
pub fn tunnel_router(hub: Hub) -> Router {
    routes(Ctx { hub, tunnel: true })
}

fn routes(ctx: Ctx) -> Router {
    Router::new()
        .route("/s/{token}", get(viewer))
        .route("/s/{token}/info", get(info))
        .route("/s/{token}/open", post(open))
        .fallback(|| async { not_found() })
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .with_state(ctx)
}

/// A running server; dropping it stops it.
pub struct Server {
    pub addr: SocketAddr,
    stop: Option<oneshot::Sender<()>>,
}

impl Server {
    pub fn stop(mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

/// Starts the server on `ip`, on a port chosen by the system. Listening
/// on one address of the local network only (never on all interfaces).
pub async fn start(hub: Hub, ip: IpAddr) -> std::io::Result<Server> {
    serve(router(hub), ip).await
}

/// Starts the server of the tunnel on the loopback address only: it is
/// reached through `cloudflared`, never directly from the network.
pub async fn start_tunnel(hub: Hub) -> std::io::Result<Server> {
    serve(tunnel_router(hub), IpAddr::from([127, 0, 0, 1])).await
}

async fn serve(router: Router, ip: IpAddr) -> std::io::Result<Server> {
    let listener = tokio::net::TcpListener::bind(SocketAddr::new(ip, 0)).await?;
    let addr = listener.local_addr()?;
    let (stop, stopped) = oneshot::channel::<()>();
    let app = router.into_make_service_with_connect_info::<SocketAddr>();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = stopped.await;
            })
            .await;
    });
    Ok(Server {
        addr,
        stop: Some(stop),
    })
}

/// Link of a share: the key only in the fragment.
pub fn share_url(addr: SocketAddr, token: &str, key: &str) -> String {
    format!("http://{addr}/s/{token}#k={key}")
}

/// Link of a share served through the tunnel (`https://….trycloudflare.com`).
pub fn tunnel_share_url(base: &str, token: &str, key: &str) -> String {
    format!("{}/s/{token}#k={key}", base.trim_end_matches('/'))
}

#[cfg(test)]
mod tests;
