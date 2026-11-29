use std::default::Default;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[derive(PartialEq, Eq)]
pub struct EncryptedSecretValue {
    pub ciphertext: String,
    pub algorithm: String,
    pub version: u32,
    pub reference: SecretReference,
}

/// The secret value codec trait.
pub trait SecretCodec: Default {
    fn encode(&self) -> Vec<u8> { Vec::new() }
    fn decode(_bytes: &[u8]) -> Result<Self, serde_json::Error>
    where
        Self: Sized,
    {
        Ok(Self::default())
    }
}

/// Re-exported codec struct.
pub use bound::SecretValueCodec;

impl Default for EncryptedSecretValue {
    fn default() -> Self {
        use crate::sync_schema::SyncResourceId;
        Self {
            ciphertext: String::new(),
            algorithm: String::new(),
            version: 1,
            reference: SecretReference {
                resource: SyncResourceId::default(),
                kind: String::new(),
                id: String::new(),
                version: String::new(),
            },
        }
    }
}

pub mod bound;

/// Reference to a secret value.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SecretReference {
    pub resource: crate::sync_schema::SyncResourceId,
    pub kind: String,
    pub id: String,
    pub version: String,
}

/// Secret identifier type.
pub type SecretId = String;

/// Payload field names.
pub fn payload_fields(_kind: &str) -> &'static [&'static str] {
    &["encrypted", "metadata"]
}

/// Secret field names.
pub fn secret_fields(_kind: &str) -> &'static [&'static str] {
    &["ciphertext", "algorithm", "version"]
}
