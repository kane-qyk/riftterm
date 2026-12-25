//! Frozen data contract for plugin preferences, deliberately separate from
//! ConnectionStore and its sync/backup document catalog.
//!
//! The plugin subsystem is removed and nothing reads or writes this document at
//! runtime. The table name and payload shape are retained verbatim so existing
//! `preferences.redb` files and any backup/restore path referencing them stay
//! valid. Do not rename or drop the table.
use redb::TableDefinition;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const PREFERENCES: TableDefinition<&str, &str> = TableDefinition::new("plugin_preferences_v1");

/// Verbatim payload contract of the removed `riftterm_core::plugins::preferences`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PluginPreferences {
    pub schema_version: u32,
    pub plugins: BTreeMap<String, PluginPreference>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PluginPreference {
    pub enabled: bool,
    pub development_source: Option<String>,
}

impl Default for PluginPreferences {
    fn default() -> Self {
        Self {
            schema_version: 1,
            plugins: BTreeMap::new(),
        }
    }
}
