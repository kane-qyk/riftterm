//! Frozen data contract for native component preferences; V1 plugin preferences
//! stay unchanged.
//!
//! Native component installation is removed and nothing reads or writes these
//! documents at runtime. The table names and payload shapes are retained verbatim
//! so existing native preference databases and any backup/restore path
//! referencing them stay valid. Do not rename or drop the tables.
use redb::TableDefinition;
use riftterm_core::native_protocol::NativeComponentId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const TABLE: TableDefinition<&str, &str> = TableDefinition::new("native_components_v1");
pub const SELECTIONS: TableDefinition<&str, &str> =
    TableDefinition::new("native_component_selections_v1");

/// Document schema version frozen at 1; readers rejected any other value.
pub const SCHEMA: u32 = 1;

/// Verbatim payload contract of the removed `riftterm_core::plugins::native::catalog`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledComponent {
    pub version: String,
    /// Digest of the signed manifest, independent of ZIP compression.
    pub digest: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeSelection {
    pub active: Option<InstalledComponent>,
    pub previous: Option<InstalledComponent>,
}

/// Verbatim payload contract of the removed `riftterm_core::plugins::native`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativePreference {
    pub disabled: bool,
    pub uninstall_pending: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativePreferences {
    pub schema_version: u32,
    pub components: BTreeMap<NativeComponentId, NativePreference>,
}

impl Default for NativePreferences {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA,
            components: BTreeMap::new(),
        }
    }
}
