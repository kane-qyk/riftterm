//! Minimal plugin preferences.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A single plugin preference.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginPreferenceEntry {
    pub enabled: bool,
}

/// Plugin preferences collection.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginPreferences {
    pub plugins: HashMap<String, PluginPreferenceEntry>,
}

impl PluginPreferences {
    /// Validate the preferences.
    pub fn validate(&self) -> Result<(), String> {
        for (key, entry) in &self.plugins {
            if key.is_empty() {
                return Err("empty plugin key".into());
            }
            if !entry.enabled && entry.enabled {
                return Err("conflicting enabled state".into());
            }
        }
        Ok(())
    }
}
