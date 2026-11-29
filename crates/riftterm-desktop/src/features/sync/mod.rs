//! Cloud sync provider adapters and cloud sync runtime.

pub(crate) mod auto_sync;
mod cloud_sync_provider;
mod cloud_sync_runtime;
mod cloud_sync_v4;
pub(crate) mod io_runtime;
pub(crate) mod operation;
mod state;
pub(in crate::features) use cloud_sync_v4::PreviewSummary as V4PreviewSummary;

pub(crate) use auto_sync::{AutoSyncRequest, AutoSyncResult, AutoSyncTrigger, run_auto_sync};
pub(in crate::features) use cloud_sync_provider::{
    cleanup_provider_snapshots, pull_provider_snapshot, push_provider_snapshot,
    recover_provider_snapshot, test_provider_connection,
};
pub(in crate::features) use state::{CloudSyncFeatureState, CloudSyncLiveState, SyncHistoryFilter};

use std::sync::{RwLock, LazyLock};

/// Lock for cloud sync operations.
pub(crate) fn cloud_sync_operation_lock() -> &'static LazyLock<RwLock<()>> {
    static LOCK: LazyLock<RwLock<()>> = LazyLock::new(|| RwLock::new(()));
    &LOCK
}

/// Result type for try_cloud_sync_operation_lock.
pub type CloudSyncLockResult = Result<
    std::sync::RwLockReadGuard<'static, ()>,
    std::sync::TryLockError<std::sync::RwLock<()>>,
>;

/// Try to acquire the cloud sync operation lock without blocking.
pub(crate) fn try_cloud_sync_operation_lock() -> CloudSyncLockResult {
    let lock = cloud_sync_operation_lock();
    // LazyLock::get gives us a direct reference to the inner RwLock
    let rwlock = std::sync::LazyLock::get(lock).ok_or(std::sync::TryLockError::WouldBlock)?;
    let guard = rwlock.try_read().map_err(|_| {
        std::sync::TryLockError::WouldBlock
    })?;
    Ok(unsafe {
        std::mem::transmute::<std::sync::RwLockReadGuard<'_, ()>, std::sync::RwLockReadGuard<'static, ()>>(guard)
    })
}

/// The sync protocol that can actually run for the configured provider.
///
/// Providers that have not passed V4 capability validation (GitHub Gist,
/// Gitee snippets) keep working through the legacy path even when a V4
/// preference was persisted before the provider changed.
pub(crate) fn effective_protocol_version(settings: &riftterm_core::CloudSyncSettings) -> u32 {
    riftterm_sync::protocol::ProviderCapabilities::effective_protocol_version(
        &settings.provider,
        settings.protocol_version,
    )
}

#[cfg(test)]
mod legacy_compat_tests;
