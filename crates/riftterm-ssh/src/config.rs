//! SSH session configuration: auth selection, host-key verification policy,
//! connection lifecycle state, and the error type.
//!
//! The types here are intentionally free of any russh or GPUI concern so they
//! can be unit tested in isolation. The live client ([`crate::client`]) turns a
//! [`SshSessionConfig`] into russh's own types at connect time.

use std::fmt;
use std::path::PathBuf;

use thiserror::Error;

/// How the user wants to authenticate to the remote host.
#[derive(Clone)]
pub enum AuthConfig {
    /// `password` authentication with the given credential.
    Password { username: String, password: String },
    /// Public-key authentication using a key file (optionally passphrased).
    PublicKey {
        /// Path to the private key (`~/.ssh/id_ed25519` etc.).
        key_path: PathBuf,
        /// Optional passphrase for an encrypted key.
        passphrase: Option<String>,
    },
}

impl AuthConfig {
    /// Username this auth method presents.
    pub fn username(&self) -> &str {
        match self {
            AuthConfig::Password { username, .. } => username,
            AuthConfig::PublicKey { .. } => "",
        }
    }
}

/// A host-key fingerprint as russh renders it (e.g. `SHA256:abcd…`).
pub type Fingerprint = String;

/// Policy deciding whether an incoming server public key is trusted.
///
/// This is the security-critical decision point; it must never
/// default-accept unknown or changed keys in production. [`HostKeyPolicy`]
/// forces an explicit choice.
#[derive(Clone, Debug)]
pub enum HostKeyPolicy {
    /// Accept the key the first time it is seen and record it in the
    /// known_hosts file (trust-on-first-use). The file is created/updated as a
    /// side effect.
    TrustOnFirstUse { known_hosts: PathBuf },
    /// Only accept keys already listed in the known_hosts file. Reject any host
    /// whose key is not present, and do not record anything.
    KnownHosts { known_hosts: PathBuf },
    /// Accept only a single exact fingerprint for the given host. Anything
    /// else is rejected. Useful for pinning a freshly-provided fingerprint.
    Pinned { host: String, fingerprint: Fingerprint },
    /// Reject every host key. Never used directly against a real server; a
    /// convenience for tests that only exercise the reject path.
    RejectUnknown,
}

/// The outcome of consulting a [`HostKeyPolicy`] against a freshly-seen key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyDecision {
    /// The key is trusted; proceed with the handshake.
    Accept,
    /// The key is untrusted; abort the connection (MITM / unknown host).
    Reject,
}

impl HostKeyPolicy {
    /// Decide whether the server's key is trusted.
    ///
    /// `host` is the host we connected to, `port` the port, and
    /// `fingerprint` the server-provided key's fingerprint.
    ///
    /// The `Pinned` and `RejectUnknown` variants are pure (no I/O) and fully
    /// covered by unit tests. `KnownHosts` / `TrustOnFirstUse` read or update a
    /// file at handshake time (see [`crate::handler`]).
    pub fn decide(&self, fingerprint: &Fingerprint) -> PolicyDecision {
        match self {
            // Pure, deterministic, and testable.
            HostKeyPolicy::Pinned { fingerprint: expected, .. } => {
                if fingerprint == expected {
                    PolicyDecision::Accept
                } else {
                    PolicyDecision::Reject
                }
            }
            HostKeyPolicy::RejectUnknown => PolicyDecision::Reject,
            // The file-backed policies decide inside the handler, which has the
            // I/O. Kept here so the pure surface stays exhaustive.
            HostKeyPolicy::KnownHosts { .. }
            | HostKeyPolicy::TrustOnFirstUse { .. } => unreachable!("file-backed policies resolve in the handler"),
        }
    }

    /// Whether this policy records the key on first use (so the host can offer
    /// to persist it).
    pub fn records_on_first_use(&self) -> bool {
        matches!(self, HostKeyPolicy::TrustOnFirstUse { .. })
    }
}

/// The lifecycle of an SSH connection as observed by the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionState {
    /// TCP connected; performing the SSH handshake.
    Connecting,
    /// Handshake done; awaiting authentication to complete.
    Authenticating,
    /// Authenticated; a shell channel is open and ready.
    Ready,
    /// The session ended cleanly (shell exited / peer disconnected).
    Closed,
    /// The session failed; carries a human-readable reason.
    Failed(String),
}

impl Default for ConnectionState {
    fn default() -> Self {
        ConnectionState::Connecting
    }
}

/// Errors produced by the SSH client.
#[derive(Debug, Error)]
pub enum SshError {
    #[error("connection failed: {0}")]
    Connect(String),
    #[error("authentication failed: {0}")]
    Auth(String),
    #[error("host key verification failed: {0}")]
    HostKey(String),
    #[error("pty request failed: {0}")]
    Pty(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid configuration: {0}")]
    Config(String),
    #[error("connection closed")]
    Closed,
    /// Internal russh error, surfaced at the transport boundary.
    #[error("ssh protocol error: {0}")]
    Protocol(String),
}

impl From<russh::Error> for SshError {
    fn from(err: russh::Error) -> Self {
        SshError::Protocol(err.to_string())
    }
}

/// A fully specified SSH session ready to be connected.
#[derive(Clone, Debug)]
pub struct SshSessionConfig {
    /// Remote host name or IP.
    pub host: String,
    /// Remote SSH port (usually 22).
    pub port: u16,
    /// Username for authentication.
    pub username: String,
    /// Chosen authentication method.
    pub auth: AuthConfig,
    /// Host-key verification policy.
    pub policy: HostKeyPolicy,
}

impl SshSessionConfig {
    /// Build a config for a plain user@host connection.
    pub fn new(host: impl Into<String>, username: impl Into<String>, auth: AuthConfig, policy: HostKeyPolicy) -> Self {
        Self {
            host: host.into(),
            port: 22,
            username: username.into(),
            auth,
            policy,
        }
    }

    /// Validate the configuration before connecting, returning a human reason
    /// for the first problem found.
    pub fn validate(&self) -> Result<(), SshError> {
        if self.host.trim().is_empty() {
            return Err(SshError::Config("host must not be empty".into()));
        }
        if !matches!(self.port, 1..=65535) {
            return Err(SshError::Config(format!("invalid port: {}", self.port)));
        }
        match &self.auth {
            AuthConfig::Password { .. } => Ok(()),
            AuthConfig::PublicKey { key_path, .. } => {
                if key_path.as_os_str().is_empty() {
                    Err(SshError::Config("public key path must not be empty".into()))
                } else {
                    Ok(())
                }
            }
        }
    }

    /// The `host:port` string russh's `connect` accepts.
    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// Convenience constructor for a known_hosts policy.
pub fn known_hosts_policy(path: impl Into<PathBuf>) -> HostKeyPolicy {
    HostKeyPolicy::KnownHosts { known_hosts: path.into() }
}

/// Convenience constructor for a trust-on-first-use policy.
pub fn trust_on_first_use(path: impl Into<PathBuf>) -> HostKeyPolicy {
    HostKeyPolicy::TrustOnFirstUse { known_hosts: path.into() }
}

impl fmt::Display for AuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuthConfig::Password { .. } => write!(f, "password"),
            AuthConfig::PublicKey { .. } => write!(f, "publickey"),
        }
    }
}

impl fmt::Debug for AuthConfig {
    /// Debug output that never exposes the secret, so configs printed during
    /// debugging do not leak passwords or passphrases.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuthConfig::Password { username, .. } => {
                f.debug_struct("Password").field("username", username).field("password", &"<redacted>").finish()
            }
            AuthConfig::PublicKey { key_path, passphrase } => {
                // A single concrete value keeps the field type inference simple.
                let shown: Box<dyn fmt::Debug> = match passphrase {
                    Some(p) if !p.is_empty() => Box::new("<redacted>"),
                    _ => Box::new("None"),
                };
                f.debug_struct("PublicKey").field("key_path", key_path).field("passphrase", &shown).finish()
            }
        }
    }
}
