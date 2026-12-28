use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use riftterm_core::{
    PortableSnapshotError, PortableSnapshotMeta, RawPortableSnapshot, decrypt_snapshot_bytes,
    encrypt_snapshot_bytes,
};

mod memory;
use memory::SnapshotMemory;

const SNAPSHOT_META_KEY: &str = "meta";
const SNAPSHOT_META_TABLE: TableDefinition<&str, &str> = TableDefinition::new("snapshot_meta");
const SNAPSHOT_ENTITIES_TABLE: TableDefinition<&str, &str> = TableDefinition::new("entity_docs");
const SNAPSHOT_V2_JSON_DOCS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("json_docs");
const SNAPSHOT_V2_TEXT_DOCS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("text_docs");

pub fn encode_raw_portable_snapshot(
    snapshot: &RawPortableSnapshot,
) -> Result<Vec<u8>, PortableSnapshotError> {
    riftterm_core::portable_snapshot::validate_raw_snapshot(snapshot)?;
    let redb_payload = encode_raw_snapshot_redb(snapshot)?;
    riftterm_core::portable_snapshot::encode_compressed_snapshot_payload(&redb_payload)
}

pub fn decode_raw_portable_snapshot(
    bytes: &[u8],
) -> Result<RawPortableSnapshot, PortableSnapshotError> {
    let payload = if riftterm_core::portable_snapshot::is_zip_snapshot_payload(bytes) {
        riftterm_core::portable_snapshot::decode_compressed_snapshot_payload(bytes)?
    } else {
        bytes.to_vec()
    };
    let snapshot = decode_raw_snapshot_redb(&payload)?;
    riftterm_core::portable_snapshot::validate_raw_snapshot(&snapshot)?;
    Ok(snapshot)
}

pub fn encode_encrypted_raw_portable_snapshot(
    snapshot: &RawPortableSnapshot,
    master_password: &str,
) -> Result<Vec<u8>, PortableSnapshotError> {
    encrypt_snapshot_bytes(master_password, &encode_raw_portable_snapshot(snapshot)?)
}

pub fn decode_encrypted_raw_portable_snapshot(
    ciphertext: &[u8],
    master_password: &str,
) -> Result<RawPortableSnapshot, PortableSnapshotError> {
    decode_raw_portable_snapshot(&decrypt_snapshot_bytes(master_password, ciphertext)?)
}

fn encode_raw_snapshot_redb(
    snapshot: &RawPortableSnapshot,
) -> Result<Vec<u8>, PortableSnapshotError> {
    let memory = SnapshotMemory::default();
    (|| -> Result<(), Box<dyn std::error::Error>> {
        let db = Database::builder().create_with_backend(memory.clone())?;
        let txn = db.begin_write()?;
        {
            let mut meta = txn.open_table(SNAPSHOT_META_TABLE)?;
            let meta_content = serde_json::to_string(&snapshot.meta)?;
            meta.insert(SNAPSHOT_META_KEY, meta_content.as_str())?;
        }
        {
            let mut entities = txn.open_table(SNAPSHOT_ENTITIES_TABLE)?;
            for (key, value) in &snapshot.entities {
                entities.insert(key.as_str(), value.as_str())?;
            }
        }
        txn.commit()?;
        Ok(())
    })()
    .map_err(|error| PortableSnapshotError::Codec(error.to_string()))?;
    Ok(memory.bytes())
}

fn decode_raw_snapshot_redb(bytes: &[u8]) -> Result<RawPortableSnapshot, PortableSnapshotError> {
    catch_unwind(AssertUnwindSafe(|| decode_raw_snapshot_redb_inner(bytes)))
        .unwrap_or(Err(PortableSnapshotError::CorruptPayload))
}

fn decode_raw_snapshot_redb_inner(
    bytes: &[u8],
) -> Result<RawPortableSnapshot, PortableSnapshotError> {
    let memory = SnapshotMemory::from_bytes(bytes)?;
    let result = (|| -> Result<RawPortableSnapshot, Box<dyn std::error::Error>> {
        let db = Database::builder().create_with_backend(memory)?;
        let read = db.begin_read()?;
        let meta_table = read.open_table(SNAPSHOT_META_TABLE)?;
        let meta_raw = meta_table
            .get(SNAPSHOT_META_KEY)?
            .ok_or("missing portable snapshot metadata")?
            .value()
            .to_string();
        // Fixed-sync snapshot kinds are cloud wire artifacts, never user
        // files: reject them with the typed error before the generic parse so
        // the distinct failure survives the catch-all mapping below.
        riftterm_core::portable_snapshot::reject_cloud_sync_snapshot_meta(&meta_raw)?;
        let meta: PortableSnapshotMeta = serde_json::from_str(&meta_raw)?;
        if meta.schema_version == 2 {
            let json_docs = read_snapshot_docs(&read, SNAPSHOT_V2_JSON_DOCS_TABLE)?;
            let text_docs = read_snapshot_docs(&read, SNAPSHOT_V2_TEXT_DOCS_TABLE)?;
            return riftterm_core::portable_snapshot::convert_v2_snapshot(
                meta, json_docs, text_docs,
            )
            .map_err(Into::into);
        }
        let entity_table = read.open_table(SNAPSHOT_ENTITIES_TABLE)?;
        let mut entities = BTreeMap::new();
        for entry in entity_table.iter()? {
            let (key, value) = entry?;
            entities.insert(key.value().to_string(), value.value().to_string());
        }
        Ok(RawPortableSnapshot {
            meta,
            entities,
            source_payload_hash: None,
        })
    })();
    result.map_err(|error| {
        if let Ok(portable) = error.downcast::<PortableSnapshotError>() {
            if let PortableSnapshotError::CloudSyncNoLongerSupported(version) = *portable {
                return PortableSnapshotError::CloudSyncNoLongerSupported(version);
            }
        }
        PortableSnapshotError::CorruptPayload
    })
}

fn read_snapshot_docs(
    read: &redb::ReadTransaction,
    definition: TableDefinition<&str, &str>,
) -> Result<BTreeMap<String, String>, Box<dyn std::error::Error>> {
    let table = read.open_table(definition)?;
    let mut docs = BTreeMap::new();
    for entry in table.iter()? {
        let (key, value) = entry?;
        docs.insert(key.value().to_string(), value.value().to_string());
    }
    Ok(docs)
}
