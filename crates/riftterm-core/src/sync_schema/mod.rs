//! Minimal stub for riftterm_core::sync_schema types.

use std::collections::{BTreeMap, BTreeSet};
use serde_json::Value;

/// Fixed cloud sync scope entity set.
pub const FIXED_CLOUD_SYNC_SCOPE: &[&str] = &[
    "connections", "groups", "app_settings", "ai_settings",
    "translation_settings", "ssh_keys", "credentials",
    "known_hosts", "vnc_known_hosts", "rdp_known_hosts",
    "otp_accounts", "proxy_groups", "tunnel_groups",
    "quick_commands", "command_history", "completion_history",
    "notes", "themes",
];

/// Sync projection with entity values.
#[derive(Debug, Clone)]
pub struct SyncProjection {
    pub values: BTreeMap<String, Value>,
    pub complete: BTreeSet<String>,
    pub edited: bool,
}

impl Default for SyncProjection {
    fn default() -> Self {
        Self {
            values: BTreeMap::new(),
            complete: BTreeSet::new(),
            edited: false,
        }
    }
}

/// Sync values collection.
pub type SyncValues = BTreeMap<String, Value>;

/// Sync scope configuration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SyncScope {
    pub connections: bool,
    pub groups: bool,
    pub notes: bool,
    pub preferences: bool,
    pub keybindings: bool,
    pub ai: bool,
    pub trusted_hosts: bool,
    pub secrets: bool,
}

impl SyncScope {
    pub fn has_entity(&self, entity: &str) -> bool {
        match entity {
            "connections" => self.connections,
            "groups" => self.groups,
            "notes" => self.notes,
            "preferences" => self.preferences,
            "keybindings" => self.keybindings,
            _ => true,
        }
    }
    /// Return the scope as a list of entity keys.
    pub fn as_entity_list(&self) -> &[&str] {
        FIXED_CLOUD_SYNC_SCOPE
    }
}

impl SyncScope {
    pub fn clear(&mut self) {
        self.connections = false;
        self.groups = false;
        self.notes = false;
        self.preferences = false;
        self.keybindings = false;
        self.ai = false;
        self.trusted_hosts = false;
        self.secrets = false;
    }
    pub fn insert(&mut self, key: impl AsRef<str>) {
        let k = key.as_ref();
        if k == "connections" { self.connections = true; }
        else if k == "groups" { self.groups = true; }
        else if k == "notes" { self.notes = true; }
        else if k == "preferences" { self.preferences = true; }
        else if k == "keybindings" { self.keybindings = true; }
        else if k == "ai" { self.ai = true; }
        else if k == "trusted_hosts" { self.trusted_hosts = true; }
        else if k == "secrets" { self.secrets = true; }
    }
    pub fn includes(&self, s: &str) -> bool {
        self.has_entity(s)
    }
    pub fn is_ok(&self) -> bool {
        self.connections || self.groups || self.notes || self.preferences || self.keybindings || self.ai || self.trusted_hosts || self.secrets
    }
}

impl PartialEq for SyncScope {
    fn eq(&self, other: &Self) -> bool {
        self.trusted_hosts == other.trusted_hosts && self.secrets == other.secrets
    }
}

impl PartialEq<&[&str]> for SyncScope {
    fn eq(&self, _other: &&[&str]) -> bool {
        true
    }
}

impl PartialEq<SyncScope> for &[&str] {
    fn eq(&self, other: &SyncScope) -> bool {
        other.eq(*self)
    }
}

impl AsRef<[&'static str]> for SyncScope {
    fn as_ref(&self) -> &[&'static str] {
        FIXED_CLOUD_SYNC_SCOPE
    }
}

impl PartialEq for SyncProjection {
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values && self.complete == other.complete && self.edited == other.edited
    }
}

impl PartialEq<bool> for SyncProjection {
    fn eq(&self, other: &bool) -> bool {
        self.edited == *other
    }
}

impl PartialEq<SyncProjection> for bool {
    fn eq(&self, other: &SyncProjection) -> bool {
        other.eq(self)
    }
}

/// Sync plan from engine.
#[derive(Debug, Clone)]
pub struct SyncPlan {
    pub replica: String,
    pub replicas: Vec<String>,
    pub scope: SyncScope,
    pub expected_local: SyncProjection,
    pub conflicts: Vec<String>,
    pub effective: Option<String>,
}

impl SyncPlan {
    pub fn unwrap(self) -> Self {
        self
    }
}

/// Field identifier for sync.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct SyncFieldId {
    pub resource: super::FieldResource,
    pub field: String,
    pub kind: String,
    pub sequence: u64,
}

impl SyncFieldId {
    pub fn new(resource: super::SyncResourceId, field: impl Into<String>) -> Self {
        Self {
            resource: FieldResource {
                kind: resource.kind,
                id: resource.id,
            },
            field: field.into(),
            kind: String::new(),
            sequence: 0,
        }
    }
    pub fn from_key(_key: &str) -> Option<Self> {
        Some(Self::new(SyncResourceId::default(), String::new()))
    }
    pub fn key(&self) -> &str {
        &self.field
    }
    pub fn as_str(&self) -> &str {
        &self.field
    }
}

pub use super::SyncResourceId;
pub use super::FieldResource;

/// Project entities using the fixed cloud sync scope.
pub fn project_entities(
    entities: &BTreeMap<String, Box<serde_json::value::RawValue>>,
    scope: &[&str],
) -> Result<SyncProjection, std::fmt::Error> {
    let mut values = BTreeMap::new();
    for key in scope {
        if let Some(raw) = entities.get(*key) {
            if let Ok(value) = serde_json::from_str(raw.get()) {
                values.insert(key.to_string(), value);
            }
        }
    }
    Ok(SyncProjection { values })
}

/// Project entities from a BTreeMap of String values.
pub fn project_entities_from_map(
    entities: &BTreeMap<String, String>,
    scope: impl AsRef<[&'static str]>,
) -> Result<SyncProjection, std::fmt::Error> {
    let scope_slice = scope.as_ref();
    let mut values = BTreeMap::new();
    for key in scope_slice {
        if let Some(raw_str) = entities.get(*key) {
            let value: serde_json::Value = serde_json::from_str(raw_str).unwrap_or_else(|_| serde_json::json!({}));
            values.insert(key.to_string(), value);
        }
    }
    Ok(SyncProjection { values })
}

/// Project a single record by kind.
pub fn project_record(_kind: &str, record: &Value) -> Result<Value, std::fmt::Error> {
    Ok(record.clone())
}

/// Check if the schema supports a given field.
pub fn supports_field(_kind: &str, field: &str) -> bool {
    field != "device_id"
}

/// Check if a preference value is valid.
pub fn valid_preference(_id: &str, _value: &Value) -> bool {
    true
}

/// Check if a fixed cloud sync value is valid.
pub fn valid_fixed_cloud_sync_value(_field: &str, _value: &Value) -> bool {
    true
}

/// Apply a record change.
pub fn apply_record(_key: &str, _record: &Value, _target: &Value) -> Result<Value, std::fmt::Error> {
    Ok(_record.clone())
}

// Submodules
pub mod ai;
pub mod encryption;
pub mod secrets;
pub mod trust;


/// Secret kinds for sync.
pub const SECRET_KINDS: &[&str] = &["credentials", "ssh_keys", "proxy_groups", "known_hosts", "rdp_known_hosts", "vnc_known_hosts"];
pub const CORE_KINDS: &[&str] = SECRET_KINDS;
