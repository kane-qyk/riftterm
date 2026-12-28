//! Persistent-store boundary and single-owner runtime.

pub mod data_directory;
pub mod native_component_preferences;
pub mod plugin_preferences;
mod portable_codec;
mod runtime;
pub mod safety_backup;
mod storage;
pub use storage::maintenance;
pub use storage::runtime_auth;

pub use runtime::{
    BootstrapSnapshot, FlushBarrier, LoadBootstrap, LoadBootstrapWithLanguage,
    LoadDeviceWindowManifest, LoadMainWindowState, LoadWorkspaceRestoreManifest,
    LoadWorkspaceStartupRestore, RequestId, SaveDeviceWindowManifest, SaveMainWindowState,
    SaveWorkspaceRestoreManifest, StoreBlockingClient, StoreClientError, StoreConfig, StoreDomain,
    StoreEvent, StoreFnRequest, StoreOperationError, StoreRequest, StoreRuntime, StoreSubmitError,
    StoreTask, StoreUiClient, store_mutation, store_request,
};

pub use storage::{
    ConfigBackupInfo, ConnectionStore, KnownHostCheck, KnownHostEntry, PreparedPortableImport,
    RdpCertificateMetadata, RdpKnownHostCheck, RemoteFileBackendCache, RemoteFileBackendCacheEntry,
    SkippedConnectionRecord, StorageError, ThemeCommitOutcome, WorkspaceStartupRestore,
};

pub use portable_codec::{
    decode_encrypted_raw_portable_snapshot, decode_raw_portable_snapshot,
    encode_encrypted_raw_portable_snapshot, encode_raw_portable_snapshot,
};
pub use riftterm_core::{
    DiagnosticsError, DiagnosticsExportInfo, DiagnosticsExportOptions, DiagnosticsRuntimeSnapshot,
    PortableSnapshotError, PortableSnapshotKind, PortableSnapshotMeta, RawPortableSnapshot,
    export_diagnostics_archive,
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use redb::{Database, TableDefinition};
    use sha2::{Digest, Sha256};

    #[test]
    fn tauri_v2_redb_snapshot_converts_without_losing_source_hash() {
        const META: TableDefinition<&str, &str> = TableDefinition::new("snapshot_meta");
        const JSON: TableDefinition<&str, &str> = TableDefinition::new("json_docs");
        const TEXT: TableDefinition<&str, &str> = TableDefinition::new("text_docs");

        let mut json_docs = BTreeMap::new();
        json_docs.insert(
            "portable-settings".to_string(),
            r#"{"general":{},"security":{},"ui":{"language":"en-US"}}"#.to_string(),
        );
        json_docs.insert("sessions".to_string(), r#"{"connections":[]}"#.to_string());
        json_docs.insert("future-doc".to_string(), r#"{"future":true}"#.to_string());
        let mut text_docs = BTreeMap::new();
        text_docs.insert("known_hosts".to_string(), "example host key".to_string());
        let hash_input = serde_json::json!({"json_docs":json_docs,"text_docs":text_docs});
        let source_hash = Sha256::digest(serde_json::to_vec(&hash_input).unwrap())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        let meta = serde_json::json!({
            "schema_version":2,"snapshot_kind":"sync","revision_id":"v2-revision",
            "device_id":"tauri-device","created_at_ms":42,"payload_hash":source_hash,
            "app_version":"1.9.0"
        });
        let path =
            std::env::temp_dir().join(format!("riftterm-v2-test-{}.redb", uuid::Uuid::new_v4()));
        {
            let db = Database::create(&path).unwrap();
            let txn = db.begin_write().unwrap();
            txn.open_table(META)
                .unwrap()
                .insert("meta", meta.to_string().as_str())
                .unwrap();
            {
                let mut table = txn.open_table(JSON).unwrap();
                for (key, value) in &json_docs {
                    table.insert(key.as_str(), value.as_str()).unwrap();
                }
            }
            {
                let mut table = txn.open_table(TEXT).unwrap();
                for (key, value) in &text_docs {
                    table.insert(key.as_str(), value.as_str()).unwrap();
                }
            }
            txn.commit().unwrap();
        }
        let bytes = std::fs::read(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let converted = crate::decode_raw_portable_snapshot(&bytes).unwrap();
        assert_eq!(converted.source_payload_hash(), source_hash);
        assert_ne!(converted.meta.payload_hash, source_hash);
        assert_eq!(converted.meta.schema_version, 3);
        assert!(converted.entities["v2_unknown_json_docs"].contains("future-doc"));
        assert_eq!(converted.entities["history"], "[]");
    }
    use super::{
        PortableSnapshotKind, RawPortableSnapshot, decode_encrypted_raw_portable_snapshot,
        decode_raw_portable_snapshot, encode_encrypted_raw_portable_snapshot,
        encode_raw_portable_snapshot,
    };

    #[test]
    fn raw_portable_snapshot_round_trips_through_store_boundary() {
        let mut snapshot = RawPortableSnapshot::backup("test-device", "test-version");
        snapshot
            .entities
            .insert("settings/default".into(), r#"{"theme":"dark"}"#.into());
        snapshot.recalculate_hash().expect("hash snapshot");

        let encoded = encode_raw_portable_snapshot(&snapshot).expect("encode snapshot");
        assert!(encoded.starts_with(b"PK\x03\x04"));
        let decoded = decode_raw_portable_snapshot(&encoded).expect("decode snapshot");

        assert_eq!(decoded.meta.snapshot_kind, PortableSnapshotKind::Backup);
        assert_eq!(decoded.meta.device_id, "test-device");
        assert_eq!(decoded.meta.entities_hash, snapshot.meta.entities_hash);
        assert_eq!(decoded.entities, snapshot.entities);
    }

    #[test]
    fn encrypted_portable_snapshot_preserves_entity_map_hash() {
        let mut snapshot = RawPortableSnapshot::backup("test-device", "test-version");
        snapshot.entities.insert(
            "future_entity".into(),
            r#"{"schema":7,"future":true}"#.into(),
        );
        snapshot.recalculate_hash().expect("hash snapshot");

        let encoded = encode_encrypted_raw_portable_snapshot(&snapshot, "test-password")
            .expect("encrypt snapshot");
        let decoded = decode_encrypted_raw_portable_snapshot(&encoded, "test-password")
            .expect("decrypt snapshot");

        assert_eq!(decoded.meta.entities_hash, snapshot.meta.entities_hash);
        assert_eq!(decoded.entities, snapshot.entities);
    }

    #[test]
    fn cloud_sync_snapshot_versions_are_rejected_with_a_typed_error() {
        fn decode_fixture(
            meta: &serde_json::Value,
        ) -> Result<RawPortableSnapshot, crate::PortableSnapshotError> {
            const META: TableDefinition<&str, &str> = TableDefinition::new("snapshot_meta");
            const ENTITIES: TableDefinition<&str, &str> = TableDefinition::new("entity_docs");
            let path = std::env::temp_dir().join(format!(
                "riftterm-cloud-reject-{}.redb",
                uuid::Uuid::new_v4()
            ));
            {
                let db = Database::create(&path).unwrap();
                let txn = db.begin_write().unwrap();
                txn.open_table(META)
                    .unwrap()
                    .insert("meta", meta.to_string().as_str())
                    .unwrap();
                txn.open_table(ENTITIES)
                    .unwrap()
                    .insert("settings", "{}")
                    .unwrap();
                txn.commit().unwrap();
            }
            let bytes = std::fs::read(&path).unwrap();
            std::fs::remove_file(path).unwrap();
            crate::decode_raw_portable_snapshot(&bytes)
        }

        for version in [4u32, 6] {
            // A realistic fixed-sync wire file carries complete metadata with
            // the legacy "sync" kind.
            let meta = serde_json::json!({
                "schema_version": version,
                "snapshot_kind": "sync",
                "revision_id": "cloud-revision",
                "device_id": "cloud-device",
                "created_at_ms": 42,
                "payload_hash": "0".repeat(64),
                "app_version": "2.0.0",
            });
            assert!(matches!(
                decode_fixture(&meta),
                Err(crate::PortableSnapshotError::CloudSyncNoLongerSupported(v)) if v == version
            ));
            // Metadata too malformed for the typed parser must still surface
            // the typed rejection instead of a generic corrupt-payload error.
            let partial = serde_json::json!({"schema_version": version});
            assert!(matches!(
                decode_fixture(&partial),
                Err(crate::PortableSnapshotError::CloudSyncNoLongerSupported(v)) if v == version
            ));
        }
    }
}
pub mod extension_authorizations;
