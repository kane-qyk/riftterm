use riftterm_core::spice::settings::{SpiceSecuritySettings, SpiceSettings};

/// Optional ports remain text while editing, so an empty value really disables
/// that transport and invalid input is not silently replaced by a previous value.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SpiceEditorDraft {
    pub(crate) tcp_port: String,
    pub(crate) tls_port: String,
    pub(crate) proxy: String,
    pub(crate) ca_pem: String,
    pub(crate) certificate_subject: String,
    pub(crate) reconnect_attempts: String,
    pub(crate) settings: SpiceSettings,
    endpoint_extra: std::collections::BTreeMap<String, serde_json::Value>,
}

impl Default for SpiceEditorDraft {
    fn default() -> Self {
        Self {
            tcp_port: String::new(),
            tls_port: "5901".into(),
            proxy: String::new(),
            ca_pem: String::new(),
            certificate_subject: String::new(),
            reconnect_attempts: "5".into(),
            // New-connection defaults must not change the compatibility defaults
            // used when deserializing saved connections with missing fields.
            settings: SpiceSettings {
                security: SpiceSecuritySettings {
                    require_tls: false,
                    ..Default::default()
                },
                ..Default::default()
            },
            endpoint_extra: Default::default(),
        }
    }
}
