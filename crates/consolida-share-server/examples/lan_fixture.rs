//! Serves one share on 127.0.0.1 for the end-to-end tests of the viewer
//! (web/e2e/share-lan.spec.ts): a real server, a real browser.
//!
//! `cargo run -p consolida-share-server --example lan_fixture -- <viewer.html> <snapshot.json>`
//!
//! Prints one JSON line `{"url": …, "pin": …, "qr": …}`, then reads commands on its
//! standard input: `revoke`, `expire`, `quit`.

use std::io::BufRead;
use std::net::IpAddr;

use consolida_core::share::lan::{generate_key, generate_pin, generate_token, hash_pin, key_text, qr_matrix};
use consolida_core::share::seal_with_key;
use consolida_share_server::{share_url, start, Hub, ServedShare};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(viewer), Some(snapshot)) = (args.next(), args.next()) else {
        return Err("usage: lan_fixture <viewer.html> <snapshot.json>".into());
    };
    let viewer = std::fs::read(viewer)?;
    let snapshot = std::fs::read(snapshot)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis();
    let now = i64::try_from(now)?;
    let expires = now + 3_600_000;

    let key = generate_key()?;
    let pin = generate_pin()?;
    let token = generate_token()?;
    let hub = Hub::new(viewer);
    hub.add(ServedShare {
        id: "S0001".into(),
        token: token.clone(),
        envelope: seal_with_key(&snapshot, &key, now, expires)?,
        pin_hash: hash_pin(&pin)?,
        expires_ms: expires,
        tunnel: false,
    });
    let server = start(hub.clone(), IpAddr::from([127, 0, 0, 1])).await?;
    let url = share_url(server.addr, &token, &key_text(&key));
    let qr = qr_matrix(&url);
    println!(
        "{}",
        serde_json::json!({ "url": url, "pin": pin.as_str(), "qr": qr })
    );

    let commands = tokio::task::spawn_blocking(move || {
        for line in std::io::stdin().lock().lines() {
            match line.as_deref().map(str::trim) {
                Ok("revoke") => {
                    hub.revoke("S0001");
                }
                Ok("expire") => {
                    hub.set_expiry("S0001", 0);
                }
                _ => break,
            }
        }
    });
    let _ = commands.await;
    server.stop();
    Ok(())
}
