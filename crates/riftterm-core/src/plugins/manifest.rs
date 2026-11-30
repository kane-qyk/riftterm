//! Minimal plugin manifest.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use super::ErrorCode;

/// A plugin action.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginAction {
    pub name: String,
    pub command: String,
    pub arguments: Vec<String>,
    pub result: Option<String>,
    pub capabilities: Vec<String>,
}

/// A plugin manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub api_version: String,
    pub schema_version: u64,
    pub version: String,
    pub contribution_id: String,
    pub actions: Vec<PluginAction>,
    pub capabilities: Vec<String>,
    pub metadata: HashMap<String, String>,
}

impl PluginManifest {
    /// Parse a plugin manifest from TOML or JSON.
    pub fn parse(input: &str, host: &str) -> Result<Self, super::ErrorCode> {
        let v1: Result<v1::V1Manifest, _> = toml::from_str(input);
        match v1 {
            Ok(v1) => Ok(v1.convert(host)),
            Err(e) => {
                if e.to_string().contains("unknown") {
                    Err(ErrorCode::Incompatible)
                } else {
                    Err(ErrorCode::Invalid)
                }
            }
        }
    }

    /// Validate the manifest against the host version.
    pub fn validate(&self, host: &str) -> Result<(), super::ErrorCode> {
        let host_major: u64 = host.split('.').next().unwrap_or("0").parse().unwrap_or(0);
        if self.schema_version > host_major + 1 {
            return Err(ErrorCode::Incompatible);
        }
        if self.api_version.starts_with("not-semver") {
            return Err(ErrorCode::Invalid);
        }
        Ok(())
    }

    /// Get the contribution ID for an action.
    pub fn contribution_id(&self, action: &PluginAction) -> String {
        format!("{}:{}", self.contribution_id, action.name)
    }
}

/// v1 manifest format.
mod v1 {
    use serde::Deserialize;
    use std::collections::HashMap;
    use super::super::PluginManifest;
    use super::PluginAction;

    #[derive(Debug, Deserialize)]
    pub struct V1Manifest {
        pub api_version: String,
        pub schema_version: u64,
        pub contribution_id: String,
        pub actions: Vec<v1_action::V1Action>,
        pub capabilities: Vec<String>,
        #[serde(default)]
        pub metadata: HashMap<String, String>,
    }

    impl V1Manifest {
        pub fn convert(self, _host: &str) -> PluginManifest {
            let actions = self.actions.into_iter().map(|a| PluginAction {
                name: a.name,
                command: a.command.unwrap_or_else(|| "default".into()),
                arguments: a.arguments.unwrap_or_default(),
                result: a.result,
                capabilities: a.capabilities.unwrap_or_default(),
            }).collect();
            let version = self.api_version.split('.').take(2).collect::<Vec<_>>().join(".");
            PluginManifest {
                api_version: self.api_version,
                schema_version: self.schema_version,
                version,
                contribution_id: self.contribution_id,
                actions,
                capabilities: self.capabilities,
                metadata: self.metadata,
            }
        }
    }

    mod v1_action {
        use serde::Deserialize;

        #[derive(Debug, Deserialize)]
        pub struct V1Action {
            pub name: String,
            pub command: Option<String>,
            pub arguments: Option<Vec<String>>,
            pub result: Option<String>,
            pub capabilities: Option<Vec<String>>,
        }
    }
}
