//! Cloudflare quick tunnel (PRD §12 channel 2, ARCHITECTURE §8): the
//! desktop shell runs the embedded `cloudflared` binary with fixed
//! arguments, pointing at the loopback share server, and reads the public
//! `https://….trycloudflare.com` address from its log. No account, no
//! configuration; the process stops with the share (expiry, revocation,
//! closing of the application).

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// Domain of Cloudflare quick tunnels.
const DOMAIN: &str = ".trycloudflare.com";

/// Public address of a quick tunnel in a line of the `cloudflared` log.
pub fn find_url(line: &str) -> Option<String> {
    let mut rest = line;
    while let Some(i) = rest.find("https://") {
        let tail = &rest[i + "https://".len()..];
        let host: String = tail
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '.')
            .collect::<String>()
            .to_ascii_lowercase();
        let host = host.trim_end_matches('.');
        if let Some(sub) = host.strip_suffix(DOMAIN) {
            let valid = !sub.is_empty()
                && !sub.contains('.')
                && sub != "api"
                && sub.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
            if valid {
                return Some(format!("https://{host}"));
            }
        }
        rest = tail;
    }
    None
}

/// Arguments given to `cloudflared` (fixed; only the port changes).
pub fn arguments(port: u16) -> Vec<String> {
    vec![
        "tunnel".into(),
        "--no-autoupdate".into(),
        "--url".into(),
        format!("http://127.0.0.1:{port}"),
    ]
}

/// A running tunnel; dropping it stops `cloudflared`.
pub struct Tunnel {
    child: Child,
    /// `https://<name>.trycloudflare.com`
    pub url: String,
}

impl Tunnel {
    /// Whether `cloudflared` is still running.
    pub fn running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn stop(mut self) {
        self.kill();
    }

    fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Tunnel {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Why a tunnel could not be opened.
#[derive(Debug)]
pub enum TunnelError {
    /// The binary is missing or cannot be run.
    Spawn(std::io::Error),
    /// No public address in time (no Internet, Cloudflare unreachable).
    NoAddress,
}

impl std::fmt::Display for TunnelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Spawn(e) => write!(f, "cloudflared: {e}"),
            Self::NoAddress => f.write_str("cloudflared: no public address"),
        }
    }
}

impl std::error::Error for TunnelError {}

fn command(binary: &Path, port: u16) -> Command {
    let mut cmd = Command::new(binary);
    cmd.args(arguments(port))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        /// No console window for the background process.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Reads a log stream to its end (the pipes must not fill up), sending
/// the first public address found.
fn watch(stream: impl std::io::Read + Send + 'static, found: mpsc::Sender<String>) {
    std::thread::spawn(move || {
        let mut sent = false;
        for line in BufReader::new(stream).lines() {
            let Ok(line) = line else { break };
            if !sent {
                if let Some(url) = find_url(&line) {
                    sent = found.send(url).is_ok();
                }
            }
        }
    });
}

/// Starts `binary` towards the loopback server on `port` and waits for
/// its public address at most `timeout`.
pub fn open(binary: &Path, port: u16, timeout: Duration) -> Result<Tunnel, TunnelError> {
    let mut child = command(binary, port).spawn().map_err(TunnelError::Spawn)?;
    let (tx, rx) = mpsc::channel();
    if let Some(err) = child.stderr.take() {
        watch(err, tx.clone());
    }
    if let Some(out) = child.stdout.take() {
        watch(out, tx);
    } else {
        drop(tx);
    }
    let mut tunnel = Tunnel {
        child,
        url: String::new(),
    };
    match rx.recv_timeout(timeout) {
        Ok(url) => {
            tunnel.url = url;
            Ok(tunnel)
        }
        Err(_) => {
            tunnel.kill();
            Err(TunnelError::NoAddress)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_public_address_is_read_from_the_log() {
        let line =
            "2026-12-06T10:00:00Z INF |  https://calm-river-blue-sky.trycloudflare.com                    |";
        assert_eq!(
            find_url(line).as_deref(),
            Some("https://calm-river-blue-sky.trycloudflare.com")
        );
        assert_eq!(
            find_url("see https://API.trycloudflare.com and https://a-b.trycloudflare.com.").as_deref(),
            Some("https://a-b.trycloudflare.com")
        );
        for line in [
            "Requesting new quick Tunnel on trycloudflare.com...",
            "https://api.trycloudflare.com",
            "https://evil.com/?x=.trycloudflare.com",
            "https://a.b.trycloudflare.com",
            "https://trycloudflare.com.evil.com",
        ] {
            assert_eq!(find_url(line), None, "{line}");
        }
    }

    #[test]
    fn arguments_are_fixed() {
        assert_eq!(
            arguments(51234),
            ["tunnel", "--no-autoupdate", "--url", "http://127.0.0.1:51234"]
        );
    }

    #[test]
    fn a_missing_binary_is_reported() {
        let err = open(
            Path::new("/nonexistent/cloudflared"),
            1,
            Duration::from_millis(50),
        );
        assert!(matches!(err, Err(TunnelError::Spawn(_))));
    }

    #[cfg(unix)]
    fn fake(dir: &Path, script: &str) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join("cloudflared");
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[cfg(unix)]
    #[test]
    fn a_tunnel_gives_its_address_and_stops_with_its_share() {
        let dir = std::env::temp_dir().join(format!("consolida-tunnel-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bin = fake(
            &dir,
            "echo \"args: $*\" >&2\necho 'INF |  https://quiet-owl.trycloudflare.com  |' >&2\nexec sleep 30",
        );
        let mut t = open(&bin, 4242, Duration::from_secs(5)).unwrap();
        assert_eq!(t.url, "https://quiet-owl.trycloudflare.com");
        assert!(t.running());
        t.kill();
        assert!(!t.running());

        // No address: the process is stopped and an error returned.
        let silent = fake(&dir, "exec sleep 30");
        assert!(matches!(
            open(&silent, 4242, Duration::from_millis(300)),
            Err(TunnelError::NoAddress)
        ));
        let failing = fake(&dir, "exit 1");
        assert!(matches!(
            open(&failing, 4242, Duration::from_secs(5)),
            Err(TunnelError::NoAddress)
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
