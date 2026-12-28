//! Cloud-sync removal migration (plan Tasks 2.1/2.2).
//!
//! `wipe_cloud_sync_residue` runs on every store open and removes the
//! cloud-sync surface listed below from the main database. It runs last in
//! the open chain: the legacy migrations write through the cloud-sync journal
//! hooks, which re-insert sync residue (e.g. `sync_v4/generation`), so only
//! a wipe after them guarantees a clean final state. The tests pin the
//! on-open behavior through the store's real public open path. The extracted
//! main-database sync surface is:
//!
//! * tables: `sync_v4_replicas`, `sync_retired_destinations_v1`,
//!   `sync_v4_field_edits`, `sync_v4_password_rotations`,
//!   `sync_selection_rotations_v1`, `sync_selection_v1`
//! * `meta` keys: `sync_v4/generation`, `sync_v4/local_replica_compression`
//! * `settings` rows: `settings/doc/cloud-sync`,
//!   `settings/doc/cloud-sync-state`, and the `cloud_sync` section inside
//!   `settings/default`
//! * legacy `text_docs` row: `cloud-sync-state`
//!
//! `sync_pointer` is deliberately absent: it exists only inside portable
//! snapshot files (portable_codec), never in the main database, and v3/v5
//! backups must stay decodable. Sync names appear as raw literals on purpose:
//! these tests pin the on-disk contract, not the in-code constants that
//! Task 2.3 removes.

use redb::{Database, ReadableTable, TableDefinition};

use super::{META_TABLE, SETTINGS_DEFAULT, SETTINGS_TABLE, TEXT_DOCS_TABLE};
use crate::storage::StorageError;

/// Sync-exclusive redb tables in the main database. The wipe deletes them by
/// table name only; the names are the on-disk contract pinned by the tests
/// below. Value types mirror what the sync modules wrote; deletion never
/// parses content, so corrupt data of any shape still wipes.
const SYNC_REPLICAS_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("sync_v4_replicas");
const SYNC_RETIRED_TABLE: TableDefinition<&str, bool> =
    TableDefinition::new("sync_retired_destinations_v1");
const SYNC_EDITS_TABLE: TableDefinition<&str, u64> = TableDefinition::new("sync_v4_field_edits");
const SYNC_V4_ROTATIONS_TABLE: TableDefinition<&str, &[u8]> =
    TableDefinition::new("sync_v4_password_rotations");
const SYNC_SELECTION_ROTATIONS_TABLE: TableDefinition<&str, &[u8]> =
    TableDefinition::new("sync_selection_rotations_v1");
const SYNC_SELECTION_TABLE: TableDefinition<&str, &[u8]> =
    TableDefinition::new("sync_selection_v1");

/// `meta` table keys written by the sync v4 generation/compression journal.
const SYNC_GENERATION_KEY: &str = "sync_v4/generation";
const SYNC_COMPRESSION_KEY: &str = "sync_v4/local_replica_compression";

/// Standalone sync settings documents and the legacy text-doc row.
const SETTINGS_CLOUD_SYNC_DOCUMENT: &str = "settings/doc/cloud-sync";
const SETTINGS_CLOUD_SYNC_STATE_DOCUMENT: &str = "settings/doc/cloud-sync-state";
const LEGACY_TEXT_CLOUD_SYNC_STATE: &str = "cloud-sync-state";

/// Section key inside the schema-neutral `settings/default` document.
const CLOUD_SYNC_SECTION: &str = "cloud_sync";

/// Wipes every cloud-sync residue from the main database.
///
/// Compatibility contract (2026-12-27 cloud-sync removal): an upgrade open
/// wipes sync credentials, replica state, and auto-sync settings. Local
/// backups, full portable snapshots, and everything outside this module's
/// documented sync surface stay untouched. Idempotent: missing tables, keys,
/// and rows are no-ops. Sync content is never parsed — removal happens by
/// name only, so corrupt or unknown-format payloads cannot block the wipe.
/// Unknown fields in `settings/default` are preserved; only the `cloud_sync`
/// section is removed.
pub(super) fn wipe_cloud_sync_residue(db: &Database) -> Result<(), StorageError> {
    let txn = db.begin_write()?;
    {
        txn.delete_table(SYNC_REPLICAS_TABLE)?;
        txn.delete_table(SYNC_RETIRED_TABLE)?;
        txn.delete_table(SYNC_EDITS_TABLE)?;
        txn.delete_table(SYNC_V4_ROTATIONS_TABLE)?;
        txn.delete_table(SYNC_SELECTION_ROTATIONS_TABLE)?;
        txn.delete_table(SYNC_SELECTION_TABLE)?;
        let mut meta = txn.open_table(META_TABLE)?;
        meta.remove(SYNC_GENERATION_KEY)?;
        meta.remove(SYNC_COMPRESSION_KEY)?;
        let mut settings = txn.open_table(SETTINGS_TABLE)?;
        settings.remove(SETTINGS_CLOUD_SYNC_DOCUMENT)?;
        settings.remove(SETTINGS_CLOUD_SYNC_STATE_DOCUMENT)?;
        // Copy the document out before writing: the access guard borrows the
        // table, and `insert` needs it mutably.
        let default_raw = settings
            .get(SETTINGS_DEFAULT)?
            .map(|raw| raw.value().to_vec());
        if let Some(updated) = match default_raw {
            Some(raw) => strip_cloud_sync_section(&raw)?,
            None => None,
        } {
            settings.insert(SETTINGS_DEFAULT, updated.as_slice())?;
        }
        let mut text = txn.open_table(TEXT_DOCS_TABLE)?;
        text.remove(LEGACY_TEXT_CLOUD_SYNC_STATE)?;
    }
    txn.commit()?;
    Ok(())
}

/// Removes the `cloud_sync` section from a `settings/default` document.
///
/// Returns `None` when the document must stay exactly as it is: unparseable
/// JSON (never rewrite user data the wipe cannot understand), a non-object
/// document, or a document without the `cloud_sync` key. Unknown sibling
/// fields are preserved verbatim.
fn strip_cloud_sync_section(raw: &[u8]) -> Result<Option<Vec<u8>>, StorageError> {
    let Ok(mut value) = serde_json::from_slice::<serde_json::Value>(raw) else {
        return Ok(None);
    };
    let Some(map) = value.as_object_mut() else {
        return Ok(None);
    };
    if map.remove(CLOUD_SYNC_SECTION).is_none() {
        return Ok(None);
    }
    Ok(Some(serde_json::to_vec(&value)?))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use redb::{Database, ReadableDatabase, TableDefinition, TableHandle};
    use riftterm_core::test_support::TestTempDir;

    use crate::storage::{ConnectionStore, DATABASE_FILE};

    const REPLICAS: TableDefinition<&str, &[u8]> = TableDefinition::new("sync_v4_replicas");
    const RETIRED: TableDefinition<&str, bool> =
        TableDefinition::new("sync_retired_destinations_v1");
    const EDITS: TableDefinition<&str, u64> = TableDefinition::new("sync_v4_field_edits");
    const V4_ROTATIONS: TableDefinition<&str, &[u8]> =
        TableDefinition::new("sync_v4_password_rotations");
    const SELECTION_ROTATIONS: TableDefinition<&str, &[u8]> =
        TableDefinition::new("sync_selection_rotations_v1");
    const SELECTION_RECORDS: TableDefinition<&str, &[u8]> =
        TableDefinition::new("sync_selection_v1");
    const META: TableDefinition<&str, &str> = TableDefinition::new("meta");
    const SETTINGS: TableDefinition<&str, &[u8]> = TableDefinition::new("settings");
    const TEXT_DOCS: TableDefinition<&str, &str> = TableDefinition::new("text_docs");
    const CONNECTIONS: TableDefinition<&str, &[u8]> = TableDefinition::new("connections");

    fn db_path(dir: &Path) -> std::path::PathBuf {
        dir.join(DATABASE_FILE)
    }

    /// Whether a table with this name exists; redb 4 reports missing tables
    /// through `list_tables`/`TableError`, not through `open_table`'s result.
    fn table_exists(read: &redb::ReadTransaction, name: &str) -> bool {
        read.list_tables()
            .unwrap()
            .any(|table| table.name() == name)
    }

    /// Seeds the full extracted sync surface plus one non-sync sentinel row.
    fn seed_sync_residue(dir: &Path) {
        let db = Database::create(db_path(dir)).unwrap();
        let txn = db.begin_write().unwrap();
        {
            txn.open_table(REPLICAS)
                .unwrap()
                .insert("sync-destination", b"sealed-replica-junk".as_slice())
                .unwrap();
            txn.open_table(RETIRED)
                .unwrap()
                .insert("retired-destination", true)
                .unwrap();
            txn.open_table(EDITS)
                .unwrap()
                .insert("connections/entity", 7)
                .unwrap();
            txn.open_table(V4_ROTATIONS)
                .unwrap()
                .insert("sync-destination", b"rotation-ticket-junk".as_slice())
                .unwrap();
            txn.open_table(SELECTION_ROTATIONS)
                .unwrap()
                .insert("sync-destination", b"selection-rotation-junk".as_slice())
                .unwrap();
            txn.open_table(SELECTION_RECORDS)
                .unwrap()
                .insert("sync-destination", b"selected-replica-junk".as_slice())
                .unwrap();
            let mut meta = txn.open_table(META).unwrap();
            meta.insert("sync_v4/generation", "7").unwrap();
            meta.insert("sync_v4/local_replica_compression", "records")
                .unwrap();
            let mut settings = txn.open_table(SETTINGS).unwrap();
            settings
                .insert(
                    "settings/doc/cloud-sync",
                    br#"{"enabled":true,"provider":"webdav"}"#.as_slice(),
                )
                .unwrap();
            settings
                .insert(
                    "settings/doc/cloud-sync-state",
                    br#"{"last_push_ms":1}"#.as_slice(),
                )
                .unwrap();
            settings
                .insert(
                    "settings/default",
                    br#"{"cloud_sync":{"enabled":true,"provider":"webdav"},"locale":"en"}"#
                        .as_slice(),
                )
                .unwrap();
            txn.open_table(TEXT_DOCS)
                .unwrap()
                .insert("cloud-sync-state", "legacy-state-text")
                .unwrap();
            txn.open_table(CONNECTIONS)
                .unwrap()
                .insert("connections/sentinel", b"sentinel-bytes".as_slice())
                .unwrap();
        }
        txn.commit().unwrap();
    }

    /// Every sync-surface element must be gone and the sentinel must survive.
    fn assert_sync_surface_wiped(dir: &Path) {
        let db = Database::open(&db_path(dir)).unwrap();
        let read = db.begin_read().unwrap();
        assert!(
            !table_exists(&read, "sync_v4_replicas"),
            "sync_v4_replicas must be dropped on open"
        );
        assert!(
            !table_exists(&read, "sync_retired_destinations_v1"),
            "sync_retired_destinations_v1 must be dropped on open"
        );
        assert!(
            !table_exists(&read, "sync_v4_field_edits"),
            "sync_v4_field_edits must be dropped on open"
        );
        assert!(
            !table_exists(&read, "sync_v4_password_rotations"),
            "sync_v4_password_rotations must be dropped on open"
        );
        assert!(
            !table_exists(&read, "sync_selection_rotations_v1"),
            "sync_selection_rotations_v1 must be dropped on open"
        );
        assert!(
            !table_exists(&read, "sync_selection_v1"),
            "sync_selection_v1 must be dropped on open"
        );
        let meta = read.open_table(META).unwrap();
        assert!(
            meta.get("sync_v4/generation").unwrap().is_none(),
            "meta key sync_v4/generation must be removed on open"
        );
        assert!(
            meta.get("sync_v4/local_replica_compression")
                .unwrap()
                .is_none(),
            "meta key sync_v4/local_replica_compression must be removed on open"
        );
        let settings = read.open_table(SETTINGS).unwrap();
        assert!(
            settings.get("settings/doc/cloud-sync").unwrap().is_none(),
            "settings row settings/doc/cloud-sync must be removed on open"
        );
        assert!(
            settings
                .get("settings/doc/cloud-sync-state")
                .unwrap()
                .is_none(),
            "settings row settings/doc/cloud-sync-state must be removed on open"
        );
        let default: serde_json::Value =
            serde_json::from_slice(settings.get("settings/default").unwrap().unwrap().value())
                .unwrap();
        assert!(
            default.get("cloud_sync").is_none(),
            "settings/default must not keep a cloud_sync section after the wipe"
        );
        assert_eq!(default["locale"], serde_json::json!("en"));
        let text = read.open_table(TEXT_DOCS).unwrap();
        assert!(
            text.get("cloud-sync-state").unwrap().is_none(),
            "legacy text row cloud-sync-state must be removed on open"
        );
        let connections = read.open_table(CONNECTIONS).unwrap();
        assert_eq!(
            connections
                .get("connections/sentinel")
                .unwrap()
                .unwrap()
                .value(),
            b"sentinel-bytes".as_slice(),
            "non-sync sentinel row must survive the wipe"
        );
    }

    #[test]
    fn open_wipes_sync_tables_and_settings_sections() {
        let dir = TestTempDir::new("riftterm-sync-removal-wipe");
        std::fs::create_dir_all(dir.path()).unwrap();
        seed_sync_residue(dir.path());
        let store = ConnectionStore::open(dir.path()).unwrap();
        let loaded = store.load_settings_value().unwrap();
        assert!(
            loaded.get("cloud_sync").is_none(),
            "settings load must not expose a cloud_sync section after the wipe"
        );
        assert_eq!(loaded["locale"], serde_json::json!("en"));
        drop(store);
        assert_sync_surface_wiped(dir.path());
    }

    #[test]
    fn open_without_sync_tables_is_noop() {
        let dir = TestTempDir::new("riftterm-sync-removal-noop");
        std::fs::create_dir_all(dir.path()).unwrap();
        {
            let db = Database::create(db_path(dir.path())).unwrap();
            let txn = db.begin_write().unwrap();
            txn.open_table(SETTINGS)
                .unwrap()
                .insert("settings/default", br#"{"locale":"fr"}"#.as_slice())
                .unwrap();
            txn.open_table(CONNECTIONS)
                .unwrap()
                .insert("connections/sentinel", b"sentinel-bytes".as_slice())
                .unwrap();
            txn.commit().unwrap();
        }
        let store = ConnectionStore::open(dir.path()).unwrap();
        let loaded = store.load_settings_value().unwrap();
        assert_eq!(loaded["locale"], serde_json::json!("fr"));
        drop(store);
        let db = Database::open(&db_path(dir.path())).unwrap();
        let read = db.begin_read().unwrap();
        assert_eq!(
            read.open_table(CONNECTIONS)
                .unwrap()
                .get("connections/sentinel")
                .unwrap()
                .unwrap()
                .value(),
            b"sentinel-bytes".as_slice(),
            "data without sync residue must survive open untouched"
        );
    }

    #[test]
    fn open_with_unparseable_sync_table_content_still_wipes() {
        let dir = TestTempDir::new("riftterm-sync-removal-garbage");
        std::fs::create_dir_all(dir.path()).unwrap();
        {
            let db = Database::create(db_path(dir.path())).unwrap();
            let txn = db.begin_write().unwrap();
            let garbage: Vec<u8> = (0..64_u32).map(|index| (index * 31 + 7) as u8).collect();
            txn.open_table(REPLICAS)
                .unwrap()
                .insert("sync-destination", garbage.as_slice())
                .unwrap();
            txn.open_table(SELECTION_RECORDS)
                .unwrap()
                .insert("sync-destination", &garbage[..24])
                .unwrap();
            txn.open_table(CONNECTIONS)
                .unwrap()
                .insert("connections/sentinel", b"sentinel-bytes".as_slice())
                .unwrap();
            txn.commit().unwrap();
        }
        // The wipe drops tables without parsing content; garbage must not
        // turn open into an error.
        let store = ConnectionStore::open(dir.path()).unwrap();
        drop(store);
        let db = Database::open(&db_path(dir.path())).unwrap();
        let read = db.begin_read().unwrap();
        assert!(
            !table_exists(&read, "sync_v4_replicas"),
            "sync_v4_replicas with unparseable content must still be dropped"
        );
        assert!(
            !table_exists(&read, "sync_selection_v1"),
            "sync_selection_v1 with unparseable content must still be dropped"
        );
        assert_eq!(
            read.open_table(CONNECTIONS)
                .unwrap()
                .get("connections/sentinel")
                .unwrap()
                .unwrap()
                .value(),
            b"sentinel-bytes".as_slice(),
            "non-sync sentinel row must survive the wipe"
        );
    }

    #[test]
    fn wipe_is_idempotent() {
        let dir = TestTempDir::new("riftterm-sync-removal-idempotent");
        std::fs::create_dir_all(dir.path()).unwrap();
        seed_sync_residue(dir.path());
        ConnectionStore::open(dir.path()).unwrap();
        // A second open finds nothing left to wipe and must not fail.
        let store = ConnectionStore::open(dir.path()).unwrap();
        drop(store);
        assert_sync_surface_wiped(dir.path());
    }
}
