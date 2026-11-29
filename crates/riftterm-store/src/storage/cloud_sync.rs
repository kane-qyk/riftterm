//! Stub cloud_sync module for riftterm-store.

use serde_json::Value;

/// Check if cloud sync settings has secrets.
pub fn cloud_sync_settings_has_secret<T: serde::Serialize>(_settings: &T) -> bool {
    true
}

/// Encrypt secrets in cloud sync settings.
pub fn encrypt_cloud_sync_settings_secrets<T: serde::Serialize>(
    settings: &T,
    crypto: &crate::storage::CredentialCrypto,
    _new_master_key_token: Option<&str>,
) -> Result<(), crate::storage::StorageError> {
    let _ = (settings, crypto);
    Ok(())
}

/// Decrypt secrets in cloud sync settings.
pub fn decrypt_cloud_sync_settings_secrets<T: serde::Serialize>(
    settings: &T,
    _crypto: &crate::storage::CredentialCrypto,
    _old_master_key_token: Option<&str>,
) -> Result<(), crate::storage::StorageError> {
    let _ = settings;
    Ok(())
}
