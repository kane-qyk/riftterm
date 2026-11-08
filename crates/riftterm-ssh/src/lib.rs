//! `riftterm-ssh` — GPUI-free SSH client transport (M2).
//!
//! The protocol layer for SSH sessions: connection, authentication (password
//! and public key), PTY/shell channel setup, host-key verification, connection
//! state machine, and terminal-size sync. It owns no GPUI state; the host drives
//! it and feeds channel data into [`riftterm_terminal`].
//!
//! * [`config`] — the pure, GPUI-free configuration and state types.
//! * [`handler`] — the russh [`Handler`] enforcing a [`HostKeyPolicy`].
//! * [`client`] — [`SshClient`], the tokio-backed live session.

mod client;
mod config;
mod handler;

pub use client::{SshClient, SshEvent};
pub use config::{
    AuthConfig, ConnectionState, Fingerprint, HostKeyPolicy, PolicyDecision, SshError,
    SshSessionConfig, known_hosts_policy, trust_on_first_use,
};
pub use handler::HostKeyHandler;
