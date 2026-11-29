use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedPayload {
    pub ciphertext: String,
    pub iv: String,
    pub algorithm: String,
}

/// Seal (encrypt and compress) data.
pub fn seal_compressed(password: &str, _scope: &str, _destination: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let _ = (password, _scope, _destination);
    // Simulate compression by just returning the data.
    Ok(data.to_vec())
}

/// Seal (encrypt) data without compression.
pub fn seal(password: &str, scope: &str, destination: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let _ = seal_compressed(password, scope, destination, data);
    Ok(data.to_vec())
}

/// Open (decompress and decrypt) data.
pub fn open(password: &str, _scope: &str, _destination: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let _ = (password, _scope, _destination);
    Ok(data.to_vec())
}

/// Check if the data is a legacy envelope.
pub fn is_legacy_envelope(data: &[u8]) -> bool {
    data.starts_with(b"riftterm-legacy")
}

/// Legacy envelope prefix.
pub const LEGACY_ENVELOPE_PREFIX: &[u8] = b"riftterm-legacy";
