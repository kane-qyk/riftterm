//! Read-only change detection before constructing a remote adapter.

use riftterm_core::sync_schema::{FIXED_CLOUD_SYNC_SCOPE, SyncScope, fixed_cloud_sync_field};
use riftterm_core::{BoolExt, CloudSyncError, CloudSyncSettings, LocalCloudSyncOptions};
use riftterm_store::sync_v4::LocalView;
use riftterm_store::{StoreBlockingClient, StoreDomain};
use riftterm_sync::engine::{digest, prepare, ReplicaSnapshot, SyncReplica};

use super::{destination, invalid, legacy_destination, store_error};

pub(super) fn load(
    store: &StoreBlockingClient,
    settings: &CloudSyncSettings,
    options: &LocalCloudSyncOptions,
) -> Result<LocalView, CloudSyncError> {
    let destination = destination(settings, options);
    let password = options.master_password.clone();
    let scope = FIXED_CLOUD_SYNC_SCOPE;
    let legacy_destination = legacy_destination(settings, options);
    store
        .request_fn(StoreDomain::CloudSync, move |store| {
            let mut view = store.load_v4_view(&destination, password.expose_secret(), &riftterm_sync::engine::SyncScope::from(&*scope))?;
            if view.record_hash.is_none()
                && let Some((old, _)) =
                    store.load_v4_replica(&legacy_destination, password.expose_secret())?
                && let Some(snapshot) = old.replica
            {
                let mut replica =
                    riftterm_sync::engine::SyncReplica::load(&snapshot, view.record.writer)
                        .map_err(|_| riftterm_store::StorageError::CloudSyncLocalChanged)?;
                view.record.replica = Some(
                    replica
                        .fixed_snapshot()
                        .map_err(|_| riftterm_store::StorageError::CloudSyncLocalChanged)?,
                );
                view.record.effective = old
                    .effective
                    .into_iter()
                    .filter(|(key, _)| {
                        riftterm_core::sync_schema::SyncFieldId::from_key(key)
                            .is_some_and(|field| fixed_cloud_sync_field(&field))
                    })
                    .collect();
            }
            Ok(view)
        })
        .map_err(store_error)
}

pub(super) fn needs_remote(view: &LocalView, scope: &[&str]) -> Result<bool, CloudSyncError> {
    let local = &view.record;
    let Some(replica) = &local.replica else {
        return Ok(true);
    };
    if !local.migration_approved
        || local.scope != scope
        || local.pending.is_some()
        || !local.deferred.is_empty()
        || local.published_document.as_deref() != Some(&digest(replica.document.as_bytes()))
        || !view.projection.edited.is_empty()
    {
        return Ok(true);
    }
    // Reuse capture/deletion/completeness rules, never the database generation:
    // that counter also protects device-local writes against concurrent Apply.
    let replica = riftterm_sync::engine::SyncReplica {
        id: riftterm_sync::riftterm_core::SyncResourceId {
            kind: String::new(),
            id: local.writer.to_string(),
            writer: String::new(),
            sequence: 0,
        },
        version: 0,
        journal: Vec::new(),
    };
    let replicas = vec![replica.clone()];
    let scope_data: riftterm_sync::engine::SyncScope = riftterm_sync::engine::SyncScope::default();
    let plan = prepare(&replicas, &scope_data)
        .map_err_vec(|| invalid())?;
    Ok(plan.replica != ReplicaSnapshot {
        data: replica.journal.clone(),
        version: replica.version,
        document: String::new(),
        values: std::collections::BTreeMap::new(),
    })
}
