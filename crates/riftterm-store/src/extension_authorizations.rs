//! Frozen data contract for local-only extension grants, isolated from legacy
//! preferences and sync documents.
//!
//! The extension store is removed and nothing reads or writes these grants at
//! runtime. The table name and payload shape are retained verbatim so existing
//! grant databases and any backup/restore path referencing them stay valid.
//! Do not rename or drop the table.
use redb::TableDefinition;
use serde::{Deserialize, Serialize};

pub const GRANTS: TableDefinition<&str, &str> = TableDefinition::new("extension_authorizations_v2");

/// Verbatim payload contract of the removed `riftterm_plugin_api` protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Network,
    LocalFilesRead,
    LocalFilesWrite,
    RemoteFilesRead,
    RemoteFilesWrite,
    SessionsRead,
    TerminalRead,
    TerminalWrite,
    RemoteExecute,
    ProcessExecute,
    Storage,
    Ui,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Scope {
    Plugin,
    Origin { origin: String },
    Directory { path: String },
    Connection { id: String },
    Executable { path: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub capability: Capability,
    pub scope: Scope,
}

/// Bound to immutable package provenance, not just a mutable display name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Authorization {
    pub plugin_id: String,
    pub source: String,
    pub grants: Vec<Grant>,
}
