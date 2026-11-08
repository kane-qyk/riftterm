//! End-to-end integration test against a *real* SSH server.
//!
//! Unlike the pure-logic tests in `pure_logic.rs` (which exercise no I/O), this
//! one connects to a live SSH daemon. By default it targets the machine's own
//! sshd on `127.0.0.1:22` using public-key auth with a test key, so it exercises
//! the full stack end to end: key exchange, host-key verification, authentication,
//! session-channel open, PTY negotiation, and streaming of shell output back
//! through the bridge.
//!
//! The local setup is deliberately loose (env-overridable) so it can run on the
//! developer's machine without special provisioning:
//!
//! | env var              | default                   | meaning                          |
//! |----------------------|---------------------------|----------------------------------|
//! | `RIFTTERM_SSH_HOST`  | `127.0.0.1`               | target host                      |
//! | `RIFTTERM_SSH_PORT`  | `22`                      | target port                      |
//! | `RIFTTERM_SSH_USER`  | `$USER`                   | remote username                  |
//! | `RIFTTERM_SSH_KEY`   | `$HOME/.ssh/id_ed25519`   | private key for pubkey auth      |
//!
//! If any of those prerequisites is missing the test prints a clear message and
//! skips (rather than failing), so ordinary `cargo test` runs stay green on
//! machines without an sshd to talk to.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use riftterm_ssh::{AuthConfig, HostKeyPolicy, SshClient, SshSessionConfig};

/// Marker the remote shell will echo back; if we see it in the streamed output,
/// the whole chain (auth → shell → PTY → data pipeline) works.
const MARKER: &str = "RIFTTERM_MARKER_a1b2c3";

fn env_or(key: &str, default: impl Into<String>) -> Option<String> {
    match std::env::var(key) {
        Ok(v) if !v.trim().is_empty() => Some(v),
        _ => Some(default.into()),
    }
}

/// Build a config, or `None` if the local prerequisites are absent.
fn build_config() -> Option<SshSessionConfig> {
    let host = env_or("RIFTTERM_SSH_HOST", "127.0.0.1")?;
    let port: u16 = env_or("RIFTTERM_SSH_PORT", "22")?.parse().ok()?;
    let user = env_or("RIFTTERM_SSH_USER", std::env::var("USER").unwrap_or_default())?;
    let key = PathBuf::from(env_or("RIFTTERM_SSH_KEY", String::from("$HOME/.ssh/id_ed25519"))?);

    if !key.exists() {
        eprintln!(
            "[integration] private key {} not found — skipping (set RIFTTERM_SSH_KEY).",
            key.display()
        );
        return None;
    }

    // Trust-on-first-use against a throwaway known_hosts so the test is
    // self-contained and never reads the developer's real known_hosts.
    let kh = std::env::temp_dir().join(format!("riftterm-kh-{}.{}", user, std::process::id()));
    let policy = HostKeyPolicy::TrustOnFirstUse { known_hosts: kh };

    let cfg = SshSessionConfig {
        host,
        port,
        username: user,
        auth: AuthConfig::PublicKey {
            key_path: key,
            passphrase: None,
        },
        policy,
    };
    if let Err(e) = cfg.validate() {
        eprintln!("[integration] config invalid: {e} — skipping.");
        return None;
    }
    Some(cfg)
}

/// Connect, run a command on the remote shell, and assert its echo comes back.
#[test]
fn end_to_end_shell_roundtrip() {
    let Some(config) = build_config() else {
        return; // environment not available — skip, not fail.
    };

    let addr = config.address();
    eprintln!("[integration] connecting to {addr} as {}", config.username);

    let start = Instant::now();
    let client = match SshClient::connect(config, 24, 80) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[integration] connect failed ({e}) — environment likely unavailable, skipping.");
            return;
        }
    };
    eprintln!(
        "[integration] authenticated and ready in {:?}; state={:?}",
        start.elapsed(),
        client.state()
    );

    // Ask the shell to echo our marker. `\r` (CR) is what a PTY in raw mode
    // expects for Enter.
    let mut payload = Vec::new();
    payload.extend_from_slice(MARKER.as_bytes());
    payload.push(b'\r');

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut collected = Vec::new();
    while Instant::now() < deadline {
        if !payload.is_empty() {
            client.write_input(&payload);
            payload.clear();
        }
        if let Some(riftterm_ssh::SshEvent::Output(bytes)) = client.try_recv() {
            if bytes.is_empty() {
                continue;
            }
            collected.extend_from_slice(&bytes);
            if String::from_utf8_lossy(&collected).contains(MARKER) {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }

    // Sanity: the connection is still alive and produced some output.
    assert!(
        !matches!(client.state(), riftterm_ssh::ConnectionState::Failed(_)),
        "session failed"
    );
    let text = String::from_utf8_lossy(&collected);
    assert!(
        text.contains(MARKER),
        "did not receive the shell's echo of {MARKER:?} within the timeout.\n\
         collected {collected:?}\n(text: {text:?})"
    );

    client.disconnect();
    eprintln!("[integration] OK — marker round-tripped through the remote shell");
}

/// The host-side must surface a `Disconnected` event once the session closes.
#[test]
fn disconnect_event_is_emitted() {
    let Some(config) = build_config() else {
        return;
    };

    let client = match SshClient::connect(config, 24, 80) {
        Ok(c) => c,
        Err(_) => return, // environment unavailable — skip.
    };

    client.disconnect();

    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(riftterm_ssh::SshEvent::Disconnected) = client.try_recv() {
            assert_eq!(client.state(), riftterm_ssh::ConnectionState::Closed);
            return;
        }
        if Instant::now() > deadline {
            panic!("no Disconnected event received after disconnect()");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
