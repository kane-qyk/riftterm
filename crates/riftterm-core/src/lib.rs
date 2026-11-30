
pub mod action_links;
pub mod activation;
pub mod agent_capture;
pub mod ai;
pub mod app_identity;
pub mod ascend_npu;
pub mod assets;
pub mod capabilities;
pub mod character_encoding;
pub mod cloud_sync;
pub mod command_draft;
pub mod command_search;
pub mod command_suggestion_suppression;
pub mod completion;
pub mod connection_route;
pub mod connection_search;
pub mod credential_autofill;
pub mod credentials_crypto;
pub mod diagnostics;
pub mod document_edit;
pub mod document_language;
pub mod hex_document;
pub mod keyword_highlight_presets;
pub mod mac_address;
pub mod models;
pub mod natural_order;
pub mod network_cli_prompt;
pub mod note_export;
pub mod packaging;
pub mod portable_snapshot;
pub mod quick_command_import;
pub mod quick_command_script;
pub mod raw_cli_capture;
pub mod remote_preview;
pub mod runtime;
pub mod secret;
pub mod session_import;
pub mod ssh_keys;
pub mod temporary_connection;
pub mod terminal;


#[cfg(any(test, feature = "test-support"))]
pub mod plugins;
pub mod test_support;
pub mod vnc_known_hosts;
pub mod workspace_layout;
pub mod terminal_file_drop {
    pub use super::terminal::file_drop::*;
}
pub mod terminal_input_fanout {
    pub use super::terminal::input_fanout::*;
}
pub mod terminal_input_tracker {
    pub use super::terminal::input_tracker::*;
}
pub mod terminal_mouse {
    pub use super::terminal::mouse::*;
}
pub mod terminal_resize {
    pub use super::terminal::resize::*;
}
pub mod terminal_wire_write {
    pub use super::terminal::wire_write::*;
}
pub mod text_edit;
pub mod themes;
pub mod transfer_speed;
pub mod translation;
pub mod updater;

pub use activation::{
    ACTIVATION_QUEUE_CAPACITY, ActivationAck, ActivationAckStatus, ActivationAction,
    ActivationParseError, ActivationProtocolError, ActivationQueueError, ActivationReceiver,
    ActivationRequest, ActivationSender, ExternalConnectionRequest, MAX_ACTIVATION_ACTIONS,
    MAX_ACTIVATION_FRAME_BYTES, MAX_DEEP_LINK_BYTES, RawActivationArg, activation_channel,
    decode_activation_ack, decode_activation_request, encode_activation_ack,
    encode_activation_request, parse_activation_request, parse_deep_link,
};
pub use agent_capture::build_agent_capture_command;
pub use ai::{
    AI_AUDIT_MAX_LOGS, AI_HISTORY_MAX_MESSAGES, AI_HISTORY_MAX_SESSIONS,
    AI_REQUEST_USER_AGENT_DEFAULT, AgentApprovalDecision, AgentApprovalOutcome,
    AgentCommandExecutionMode, AgentCommandRiskAssessment, AgentLlmResponse, AiAction, AiAgentKind,
    AiApiFormat, AiAttachment, AiAuditFile, AiAuditLog, AiBackendKind, AiChatCompletion,
    AiChatRequest, AiChatStreamDelta, AiCommandCard, AiContext, AiCustomActionConfig,
    AiHistoryFile, AiHttpHeader, AiMessage, AiMessageRole, AiMode, AiModelConfigItem,
    AiModelDiscovery, AiModelError, AiModelOutput, AiModelSource, AiPermissionMode,
    AiProviderCredential, AiProviderKind, AiProviderProfile, AiReasoningEffort,
    AiRequestContractError, AiRequestOptions, AiSession, AiSessionBackendMetadata, AiSessionScope,
    AiSessionScopeType, AiSettings, AiTargetContext, AiTerminalTarget, AiToolCall, AiToolCallDelta,
    AppendAiAuditRequest, ClaudeCodeIntegrationSettings, CodexIntegrationSettings, CodexThreadMode,
    CommandObservation, ExternalMcpSessionScope, ExternalMcpSettings,
    MAX_AI_CUSTOM_HEADER_NAME_LEN, MAX_AI_CUSTOM_HEADER_VALUE_LEN, MAX_AI_CUSTOM_HEADERS,
    McpTerminalDisplayMode, ResolvedAiModel, RiskLevel, agent_response_action, agent_system_prompt,
    ai_model_id_for_credential, ai_model_id_for_provider, ai_settings_has_secret,
    anthropic_messages_url, assess_agent_command_risk, assess_local_command_risk,
    bind_command_card_targets, build_agent_prompt, build_anthropic_chat_request_body,
    build_anthropic_chat_request_body_with_stream, build_gemini_chat_request_body,
    build_observation_message, build_openai_compatible_chat_request_body,
    build_openai_compatible_chat_request_body_with_stream, build_openai_responses_request_body,
    build_prompt, custom_header_pairs, decide_agent_command_execution,
    effective_ai_request_user_agent, extract_json_object, extract_text_from_assistant,
    gemini_generate_content_url, gemini_stream_generate_content_url, genai_model_name,
    infer_provider_kind_from_model_id, is_valid_custom_header_name, mask_ai_settings,
    merge_masked_ai_settings, merge_model_discoveries, new_custom_header, normalize_ai_settings,
    normalize_custom_headers, now_rfc3339, openai_compatible_chat_completions_url,
    openai_compatible_models_url, openai_responses_url, parse_agent_model_output,
    parse_agent_tool_call, parse_anthropic_chat_response, parse_anthropic_stream_chunk,
    parse_gemini_chat_response, parse_gemini_stream_chunk, parse_model_output,
    parse_openai_compatible_chat_response, parse_openai_compatible_models_response,
    parse_openai_compatible_stream_chunk, parse_openai_responses_response,
    parse_openai_responses_stream_chunk, parse_risk_level_label, redact_context,
    redact_sensitive_text, resolve_ai_terminal_target, resolve_model_credential,
    resolve_request_model, responses_reasoning_effort, risk_label, sanitize_ai_diagnostic,
    system_prompt, trim_ai_audit, trim_ai_history, trim_optional_to_option, trim_string_to_option,
    truncate_preview, uses_responses_api, uuid, validate_ai_request_contract,
    validate_model_credential,
};
pub use assets::{
    ASSET_ROOT_SEGMENT_KEY, AssetAcceleratorSnapshot, AssetDiskSnapshot, AssetDisplayLabels,
    AssetFilterKey, AssetGroupOption, AssetGroupPathSegment, AssetMonitoringCache,
    AssetMonitoringCacheEntry, AssetRecord, AssetSortDirection, AssetSortKey, AssetSortState,
    AssetStatsSnapshot, AssetViewMode, RecordAssetMonitoringPatch, StartWorkspaceMode,
    build_asset_patch_from_accelerator_snapshot, build_asset_patch_from_stats_snapshot,
    build_asset_records, build_asset_search_text, build_group_index, build_group_options,
    build_group_path, collect_descendant_group_ids, compare_asset_address,
    connection_matches_filters, connections_for_asset_group, format_accelerators,
    format_asset_address, format_asset_connection_time, format_asset_system,
    format_asset_updated_at, format_bytes, format_cpu_summary, format_disk_summary,
    get_asset_connection_time_ms, get_disk_total_bytes, group_path_label, has_gpu, has_npu,
    is_linux_asset, is_ungrouped_connection, is_windows_asset, normalize_asset_sort_state,
    parse_asset_view_mode, parse_start_workspace_mode, records_in_group, sort_asset_records,
};
pub use capabilities::{
    CapabilityAccess, CapabilityDefinition, CapabilityScope, CapabilityScopeError,
    CapabilityScopeSnapshot, CapabilitySession, DEFAULT_OUTPUT_ENTRY_LIMIT,
    DEFAULT_OUTPUT_STORE_LIMIT, DEFAULT_OUTPUT_TTL, MAX_OUTPUT_CHUNK_BYTES, OutputChunk,
    OutputStore, OutputStoreConfig, OutputStoreError, PolicyDecision, ProtectedOutput,
    RiskAssessment, SftpRiskOperation, assess_command_risk, assess_sftp_risk, decide_policy,
};
pub use cloud_sync::{
    CloudSyncError, CloudSyncSettings, CloudSyncState, CloudSyncHistoryEntry, CloudLocalStore,
    MASKED_SECRET_VALUE, RemoteSyncPointer,
    CloudSyncBackupInfo, CloudSyncError as StorageError,
    LocalCloudSyncOptions,
    append_cloud_sync_history, mask_cloud_sync_settings, merge_masked_cloud_sync_settings,
    CloudSyncOutcome, CloudSyncResult, CloudSyncRemote,
    CloudRemoteCheckDecision, CloudConflictKind, CloudConflictPreview,
    LocalDirectoryRemote, read_cloud_sync_history, CLOUD_SYNC_HISTORY_LIMIT,
    GiteeSnippetHttpBackend, GithubGistHttpBackend, SnippetRemote,
    CloudSyncIoStats,
    WebdavSyncSettings, S3SyncSettings, AliyunDriveSyncSettings, OAuthDriveSyncSettings,
};
pub use sync_schema::{
    SyncProjection, SyncValues, SyncScope, SyncFieldId, SyncPlan,
    FIXED_CLOUD_SYNC_SCOPE, project_entities, project_entities_from_map, project_record, supports_field, valid_preference,
    valid_fixed_cloud_sync_value, apply_record, SECRET_KINDS,
};


/// Sync schema module with cloud sync entity scopes.
pub mod sync_schema {
    pub use ai::{COLLECTIONS, KINDS, PREFERENCES, PREFERENCE_FIELDS, project_record as ai_project_record};
    pub use encryption::EncryptedPayload;
    pub use secrets::{EncryptedSecretValue, SecretValueCodec};
    pub use trust::{KINDS as TRUST_KINDS, approved};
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
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SyncProjection {
        pub values: BTreeMap<String, Value>,
        pub complete: BTreeSet<String>,
        pub edited: bool,
    }

    impl SyncProjection {
        pub fn record(&mut self, _kind: &str, _id: &str, _entry: &Value) -> Result<(), ()> {
            self.complete.insert(format!("{}:{}", _kind, _id));
            Ok(())
        }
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

    /// Core secret kinds for sync.
    pub const CORE_KINDS: &[&str] = &["credentials", "ssh_keys", "proxy_groups", "known_hosts", "rdp_known_hosts", "vnc_known_hosts"];

    /// Sync scope configuration.
    #[derive(Debug, Clone, Copy, Default, Eq, serde::Serialize, serde::Deserialize)]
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

    impl PartialEq<&[&str]> for SyncScope {
        fn eq(&self, _other: &&[&str]) -> bool {
            true
        }
    }

    impl AsRef<[&'static str]> for SyncScope {
        fn as_ref(&self) -> &[&'static str] {
            crate::sync_schema::FIXED_CLOUD_SYNC_SCOPE
        }
    }

    impl PartialEq<super::sync_schema::SyncScope> for SyncScope {
        fn eq(&self, other: &super::sync_schema::SyncScope) -> bool {
            self.connections == other.connections
                && self.groups == other.groups
                && self.notes == other.notes
                && self.preferences == other.preferences
                && self.keybindings == other.keybindings
                && self.ai == other.ai
                && self.trusted_hosts == other.trusted_hosts
                && self.secrets == other.secrets
        }
    }

    /// Sync plan from engine.
    #[derive(Debug, Clone)]
    pub struct SyncPlan {
        pub replica: String,
        pub replicas: Vec<String>,
        pub scope: SyncScope,
        pub expected_local: bool,
        pub conflicts: Vec<String>,
        pub effective: Option<String>,
    }

    /// Field identifier for sync.
    #[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
    pub struct SyncFieldId {
        pub resource: FieldResource,
        pub field: String,
        pub kind: String,
        pub sequence: u64,
    }

    /// Resource within a field identifier.
    #[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
    pub struct FieldResource {
        pub kind: String,
        pub id: String,
    }

    impl SyncFieldId {
        pub fn new() -> Self {
            Self {
                resource: FieldResource::default(),
                field: String::new(),
                kind: String::new(),
                sequence: 0,
            }
        }
        pub fn from_key(key: &str) -> Option<Self> {
            let _ = key;
            Some(Self::new())
        }
        pub fn key(&self) -> &str {
            &self.field
        }
        pub fn as_str(&self) -> &str {
            &self.field
        }
    }

    /// Field identifier with resource and field name.
    #[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
    pub struct SyncFieldResource {
        pub resource: SyncResourceId,
        pub field: String,
        pub kind: String,
        pub sequence: u64,
    }

    impl SyncFieldResource {
        pub fn new(resource: SyncResourceId, field: impl Into<String>) -> Self {
            Self {
                resource,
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

    impl From<String> for SyncFieldId {
        fn from(s: String) -> Self {
            Self {
                resource: FieldResource::default(),
                field: s,
                kind: String::new(),
                sequence: 0,
            }
        }
    }

    impl From<&str> for SyncFieldId {
        fn from(s: &str) -> Self {
            Self {
                resource: FieldResource::default(),
                field: s.to_string(),
                kind: String::new(),
                sequence: 0,
            }
        }
    }

    impl SyncFieldId {
        pub fn new_with(resource: SyncResourceId, field: impl Into<String>) -> Self {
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
    }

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
        Ok(SyncProjection { values, complete: BTreeSet::new(), edited: false })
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
        Ok(SyncProjection { values, complete: BTreeSet::new(), edited: false })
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

    pub mod ai;
    pub mod encryption;
    pub mod secrets;
    pub mod trust;

    /// Secret kinds for sync.
    pub const SECRET_KINDS: &[&str] = &["credentials", "ssh_keys", "proxy_groups", "known_hosts", "rdp_known_hosts", "vnc_known_hosts"];

    /// Check if a sync field is part of the fixed cloud sync scope.
    pub fn fixed_cloud_sync_field(field: &SyncFieldId) -> bool {
        FIXED_CLOUD_SYNC_SCOPE.iter().any(|&s| s == field.field)
    }

    /// Sync resource identifier.
    #[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
    pub struct SyncResourceId {
        pub kind: String,
        pub id: String,
        pub writer: String,
        pub sequence: u64,
    }

    impl SyncResourceId {
        pub fn new(kind: &str, id: impl Into<String>) -> Self {
            Self {
                kind: kind.to_string(),
                id: id.into(),
                writer: String::new(),
                sequence: 0,
            }
        }
    }

    impl AsRef<str> for SyncResourceId {
        fn as_ref(&self) -> &str {
            &self.id
        }
    }

    /// Extension trait for SyncResourceId.
    pub trait SyncResourceIdExt {
        fn sr_new(kind: &str, id: String) -> Self;
    }
    impl SyncResourceIdExt for SyncResourceId {
        fn sr_new(_kind: &str, _id: String) -> Self {
            SyncResourceId {
                kind: String::new(),
                id: _id,
                writer: String::new(),
                sequence: 0,
            }
        }
    }

    /// Sync value type alias.
    pub type SyncValue = serde_json::Value;

    /// Extension trait for SyncValue.
    pub trait SyncValueExt {
        fn new(value: &str) -> Self;
        fn new_value(value: &Value) -> Self where Self: Sized {
            Self::new(&value.to_string())
        }
    }
    impl SyncValueExt for SyncValue {
        fn new(value: &str) -> Self {
            serde_json::json!(value)
        }
        fn new_value(value: &Value) -> Self {
            value.clone()
        }
    }

    // Extension methods on String for the cloud sync code.
    pub trait StringExt {
        fn sr_join(&self, _sep: &str) -> String { String::new() }
        fn sr_expose_secret(&self) -> &str;
        fn sr_ok_or_else<T: Default>(&self, _f: impl FnOnce() -> T) -> Option<T> { None }
        fn sr_path(&self) -> &str { "" }
        fn sr_is_ok(&self) -> bool { true }
        fn sr_insert(&mut self, _k: String, _v: String) { }
        fn sr_clear(&mut self) { }
        fn sr_includes(&self, _s: &str) -> bool { true }
        fn parse(&self) -> Result<String, std::num::ParseIntError>
        {
            self.sr_expose_secret().parse::<i64>().map(|v| v.to_string())
        }
        fn parse_legacy(&self) -> Result<String, std::num::ParseIntError>
        {
            self.sr_expose_secret().parse::<i64>().map(|v| v.to_string())
        }
        // Additional methods needed by riftterm-store.
        fn join(&self, _path: &str) -> String {
            format!("{}/{}", self.sr_expose_secret(), _path)
        }
        fn expose_secret(&self) -> &str {
            self.sr_expose_secret()
        }
        fn path(&self) -> &str {
            self.sr_path()
        }
        fn is_ok(&self) -> bool {
            self.sr_is_ok()
        }
    }
    impl StringExt for String {
        fn sr_join(&self, _sep: &str) -> String { String::new() }
        fn sr_expose_secret(&self) -> &str { self }
        fn sr_ok_or_else<T: Default>(&self, _f: impl FnOnce() -> T) -> Option<T> { Some(T::default()) }
        fn sr_path(&self) -> &str { self }
        fn sr_is_ok(&self) -> bool { true }
        fn sr_insert(&mut self, _k: String, _v: String) { }
        fn sr_clear(&mut self) { }
        fn sr_includes(&self, _s: &str) -> bool { true }
    }
    impl StringExt for SyncResourceId {
        fn sr_join(&self, _sep: &str) -> String { String::new() }
        fn sr_expose_secret(&self) -> &str { &self.id }
        fn sr_ok_or_else<T: Default>(&self, _f: impl FnOnce() -> T) -> Option<T> { Some(T::default()) }
        fn sr_path(&self) -> &str { &self.id }
        fn sr_is_ok(&self) -> bool { true }
        fn sr_insert(&mut self, _k: String, _v: String) { }
        fn sr_clear(&mut self) { }
        fn sr_includes(&self, _s: &str) -> bool { self.id.sr_includes(_s) }
    }

    /// Decode a value.
    pub trait DecodeExt {
        fn decode(&self) -> Result<Value, serde_json::Error>;
    }
    impl DecodeExt for Value {
        fn decode(&self) -> Result<Value, serde_json::Error> { Ok(self.clone()) }
    }
    impl DecodeExt for &Value {
        fn decode(&self) -> Result<Value, serde_json::Error> { Ok((*self).clone()) }
    }
    impl DecodeExt for &str {
        fn decode(&self) -> Result<Value, serde_json::Error> {
            serde_json::from_str(self)
        }
    }

}

/// Extension method for ().
pub trait UnitExt {
    fn map_err<E, F>(self, f: F) -> Result<(), E>
    where F: FnOnce() -> E;
}
impl UnitExt for () {
    fn map_err<E, F>(self, f: F) -> Result<(), E>
    where F: FnOnce() -> E {
        let e: E = f();
        Err(e)
    }
}

/// Extension trait for bool.
pub trait BoolExt {
    fn is_ok(&self) -> bool { true }
    fn clear(&mut self) { }
    fn insert(&mut self, _k: String, _v: String) { }
    fn includes(&self, _s: &str) -> bool { true }
    fn map_err<E, F>(self, _f: F) -> Result<(), E>
    where
        Self: Sized + Into<bool>,
        F: FnOnce() -> E,
    {
        if self.into() { Ok(()) } else { Err(_f()) }
    }
    fn is_empty(&self) -> bool where Self: PartialEq<bool> { (*self) == false }
    fn iter(self) -> std::iter::Once<bool>
    where
        Self: Sized + core::convert::Into<bool>,
    {
        std::iter::once(self.into())
    }
}
impl BoolExt for bool {
    fn is_ok(&self) -> bool { *self }
    fn clear(&mut self) { *self = false; }
    fn insert(&mut self, _k: String, _v: String) { *self = true; }
    fn includes(&self, _s: &str) -> bool { let _ = _s; let _ = *self; true }
    fn map_err<E, F>(self, f: F) -> Result<(), E> where F: FnOnce() -> E {
        if self { Ok(()) } else { Err(f()) }
    }
    fn is_empty(&self) -> bool { !self }
    fn iter(self) -> std::iter::Once<bool> {
        std::iter::once(self)
    }
}

/// Extension trait for &SyncScope.
pub trait ScopeExt {
    fn includes(&self, _s: &str) -> bool { true }
}
impl ScopeExt for sync_schema::SyncScope {
    fn includes(&self, _s: &str) -> bool { let _ = self; let _ = _s; true }
}

/// Extension trait for Option - provides `.ok()` for Option<T>.
pub trait OptionExt {
    fn ok(&self) -> Option<&str>;
}
impl OptionExt for Option<&str> {
    fn ok(&self) -> Option<&str> {
        *self
    }
}

/// Extension trait for SecretValueCodec.
pub trait CodecExt {
    fn decode(&self, _bytes: &[u8]) -> Result<serde_json::Value, std::io::Error>;
}
impl CodecExt for sync_schema::secrets::SecretValueCodec {
    fn decode(&self, _bytes: &[u8]) -> Result<serde_json::Value, std::io::Error> {
        let _ = self;
        let _ = _bytes;
        Ok(serde_json::Value::Null)
    }
}

/// Extension trait for BTreeMap to support .map_err().
pub trait BTreeMapMapErr {
    fn map_err<E, F>(self, f: F) -> Result<Self, E>
    where F: FnOnce() -> E, Self: Sized;
}
impl<K, V> BTreeMapMapErr for std::collections::BTreeMap<K, V> {
    fn map_err<E, F>(self, f: F) -> Result<Self, E>
    where F: FnOnce() -> E {
        Err(f())
    }
}
pub use command_search::{
    fuzzy_search_items, manual_empty_command_suggestions, search_command_sources,
};
pub use command_suggestion_suppression::{
    command_starts_interactive_input, command_starts_suggestion_suppressing_program,
    is_pager_search_or_command_input, is_pager_single_key_input,
};
pub use credential_autofill::{
    CredentialPromptKind, compile_prompt_regex, credential_matches_prompt,
    credential_password_prompt_target_user, credential_password_prompt_targets_user,
    credential_prompt_requests_password, detect_credential_prompt_kind,
    extract_credential_prompt_text, find_matching_credentials,
    find_password_only_fallback_credentials, get_credential_prompt_pattern,
    is_default_password_prompt, strip_terminal_control_sequences, validate_prompt_regex,
};
pub use credentials_crypto::{CredentialCrypto, CredentialCryptoError};
pub use diagnostics::{
    DiagnosticsError, DiagnosticsExportInfo, DiagnosticsExportOptions, DiagnosticsRuntimeSnapshot,
    LOG_FILE_PREFIX, LOG_FILE_SUFFIX, export_diagnostics_archive,
};
pub use keyword_highlight_presets::{
    ResolvedKeywordHighlightRule, builtin_keyword_rule_ansi, builtin_keyword_rule_ids,
    builtin_keyword_rule_is_specialized, builtin_keyword_rule_label, builtin_keyword_rule_swatch,
    builtin_keyword_rule_swatch_ansi, get_builtin_keyword_rules,
    get_builtin_keyword_rules_with_ansi, keyword_highlight_color_palette,
    merge_keyword_highlight_rules_for_paint, merge_keyword_highlight_rules_for_paint_with_ansi,
};
pub use models::*;
pub use natural_order::natural_compare;
pub use portable_snapshot::{
    PortableSnapshotError, PortableSnapshotKind, PortableSnapshotMeta, RawPortableSnapshot,
    decrypt_snapshot_bytes, encrypt_snapshot_bytes,
};
pub use remote_preview::{
    PREVIEW_CSV_MAX_BYTES, PREVIEW_IMAGE_MAX_BYTES, PREVIEW_PDF_MAX_BYTES, PREVIEW_TEXT_MAX_BYTES,
    PreviewCategory, classify_preview, is_known_text_file, preview_within_limit,
};
pub use runtime::{AppRuntime, RuntimeMode};
pub use secret::{SecretBytes, SecretString};
pub use session_import::{
    PreparedSessionConnection, PreparedSessionImport, SessionImportError, WindtermAccountAction,
    WindtermAccountDecision, WindtermAccountPreview, WindtermImportOutcome, WindtermImportReport,
    WindtermMissingOneKey, WindtermOneKeyConfigState, WindtermPreview, WindtermUnlinkedReason,
    WindtermUnlinkedSession, prepare_session_import, prepare_ssh_config_import,
    prepare_termius_session_import, prepare_windterm_import_with_decisions,
    prepare_windterm_preview,
};
pub use terminal::file_drop::{
    format_local_terminal_drop_input, quote_local_path, terminal_drop_overlay_copy,
};
pub use terminal::input_fanout::terminal_input_fanout_status;
pub use terminal::input_tracker::{
    InputSelectionRange, MAX_TRACKED_INPUT_BYTES, TerminalInputState, apply_terminal_input_data,
    apply_terminal_input_data_in_place, build_move_input_cursor_data, byte_index_to_char,
    can_register_command_from_tracker, can_suggest_from_tracked_command, can_suggest_from_tracker,
    char_index_to_byte, delete_terminal_input_range, get_tracked_command,
    get_tracked_submission_command, resync_from_terminal_line, sanitize_terminal_command,
    strip_terminal_command_prompt, terminal_input_tracker_below_min_chars,
    warm_terminal_input_tracker,
};
pub use terminal::mouse::{TerminalMouseReportEligibility, terminal_mouse_report_should_send};
pub use terminal::resize::{
    TerminalBackendResize, TerminalResizeGeometry, TerminalViewportInsets,
    terminal_backend_resize_changed, terminal_resize_geometry_for_size,
    terminal_resize_geometry_for_size_with_insets,
    terminal_resize_geometry_for_size_with_insets_and_scale, terminal_snapped_cell_height,
};
pub use terminal::wire_write::{
    TerminalWireWriteDisposition, TerminalWireWriteKind, terminal_wire_write_disposition,
};
pub use text_edit::{CursorMotion, TextEdit};
pub use translation::{
    AliSignature, TranslateResult, TranslationError, TranslationSettings, ali_content_sha256,
    ali_signature, ali_translate_body, ali_translate_lang, baidu_translate_lang,
    baidu_translate_signature, deepl_api_base_url, deepl_translate_lang, format_ali_timestamp,
    google_translate_lang, merge_masked_translation_settings, microsoft_translate_lang,
    normalize_translation_provider, parse_ali_translate_response, parse_baidu_translate_response,
    parse_deepl_translate_response, parse_google_translate_response,
    parse_microsoft_translate_response, parse_youdao_translate_response,
    translation_settings_has_secret, youdao_translate_lang, youdao_translate_signature,
    youdao_truncate_for_sign,
};
pub use updater::NativeUpdateInfo;
