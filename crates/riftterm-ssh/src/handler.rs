//! russh client [`Handler`] implementing [`HostKeyPolicy`] checks.
//!
//! The critical security step in SSH is verifying the server's public key so
//! the client isn't talking to a man-in-the-middle. russh calls
//! [`client::Handler::check_server_key`] once key exchange completes; this
//! module answers that call according to the configured [`HostKeyPolicy`].

use std::path::Path;

use russh::keys::known_hosts;
use russh::keys::{HashAlg, PublicKeyOrCertificate};
use russh::client::Handler;

use crate::config::{HostKeyPolicy, PolicyDecision, SshError};

/// russh client handler that enforces [`HostKeyPolicy`].
///
/// Only [`Handler::check_server_key`] is meaningfully implemented; every other
/// callback is a no-op, which is exactly what a shell channel does not care
/// about. All the work is in deciding whether to trust the server key.
#[derive(Clone)]
pub struct HostKeyHandler {
    pub policy: HostKeyPolicy,
    pub host: String,
    pub port: u16,
}

impl Default for HostKeyHandler {
    fn default() -> Self {
        Self {
            policy: HostKeyPolicy::RejectUnknown,
            host: String::new(),
            port: 22,
        }
    }
}

impl HostKeyHandler {
    /// Whether the presented key is trusted under this policy.
    ///
    /// `Pinned`/`RejectUnknown` are pure. `KnownHosts`/`TrustOnFirstUse` read
    /// (and, for trust-on-first-use, append to) the known_hosts file.
    pub fn check(&self, server_key: &PublicKeyOrCertificate) -> Result<PolicyDecision, SshError> {
        let fp = fingerprint(server_key)?;
        match &self.policy {
            // Pure, deterministic, and testable.
            HostKeyPolicy::Pinned { .. } | HostKeyPolicy::RejectUnknown => Ok(self.policy.decide(&fp)),
            HostKeyPolicy::KnownHosts { known_hosts: path }
            | HostKeyPolicy::TrustOnFirstUse { known_hosts: path } => check_known_hosts(
                &self.host,
                self.port,
                path,
                &fp,
                &self.policy,
                server_key,
            ),
        }
    }
}

impl Handler for HostKeyHandler {
    type Error = SshError;

    async fn check_server_key(
        &mut self,
        server_public_key: &PublicKeyOrCertificate,
    ) -> std::result::Result<bool, Self::Error> {
        match self.check(server_public_key) {
            Ok(PolicyDecision::Accept) => Ok(true),
            Ok(PolicyDecision::Reject) => Err(SshError::HostKey("server key not trusted by policy".into())),
            Err(e) => Err(e),
        }
    }
}

/// Consult the known_hosts file at `path` for `host:port`.
///
/// `KnownHosts` only accepts an existing match. `TrustOnFirstUse` additionally
/// records an unknown key so future checks succeed.
fn check_known_hosts(
    host: &str,
    port: u16,
    path: &Path,
    fp: &String,
    policy: &HostKeyPolicy,
    server_key: &PublicKeyOrCertificate,
) -> Result<PolicyDecision, SshError> {
    let known = known_hosts::known_host_keys_path(host, port, path)
        .map_err(|e| SshError::HostKey(format!("failed to read known_hosts: {e}")))?;
    let trusted = known.iter().any(|(_, k)| fingerprint_key(k) == Some(fp.clone()));
    if trusted {
        return Ok(PolicyDecision::Accept);
    }
    match policy {
        // Unknown key under trust-on-first-use: accept, then record it.
        HostKeyPolicy::TrustOnFirstUse { .. } => {
            if let Err(e) = known_hosts::learn_known_hosts_path(host, port, &server_key.public_key(), path) {
                tracing::warn!("trust-on-first-use: could not record key: {e}");
            }
            Ok(PolicyDecision::Accept)
        }
        HostKeyPolicy::KnownHosts { .. } => Ok(PolicyDecision::Reject),
        // These never reach here; kept exhaustive.
        HostKeyPolicy::Pinned { .. } | HostKeyPolicy::RejectUnknown => unreachable!(),
    }
}

/// Compute the SHA256 fingerprint of a public key or certificate as a string.
pub fn fingerprint(key: &PublicKeyOrCertificate) -> Result<String, SshError> {
    Ok(key.public_key().fingerprint(HashAlg::Sha256).to_string())
}

/// Compute the fingerprint of a raw `ssh_key::PublicKey`.
fn fingerprint_key(key: &russh::keys::PublicKey) -> Option<String> {
    Some(key.fingerprint(HashAlg::Sha256).to_string())
}
