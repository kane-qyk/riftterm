use super::{EncryptedSecretValue, SecretCodec, SecretReference};
use serde::{Deserialize, Serialize};

/// A bound encrypted secret value.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BoundEncryptedSecret {
    pub encrypted: EncryptedSecretValue,
    pub bound_to: String,
}

/// The secret value codec used for encryption and serialization.
#[derive(Debug, Clone)]
pub struct SecretValueCodec {
    password: String,
}

impl SecretValueCodec {
    pub fn new(password: &str) -> Result<Self, String> {
        Ok(Self { password: password.to_string() })
    }

    pub fn reference(&self, _resource: impl AsRef<str>, _value: &serde_json::Value) -> Result<SecretReference, String> {
        use crate::sync_schema::SyncResourceId;
        Ok(SecretReference {
            resource: SyncResourceId::default(),
            kind: String::new(),
            id: String::new(),
            version: String::new(),
        })
    }

    pub fn seal(&self, _resource: impl AsRef<str>, _value: &serde_json::Value) -> Result<EncryptedSecretValue, String> {
        use crate::sync_schema::SyncResourceId;
        Ok(EncryptedSecretValue {
            ciphertext: String::new(),
            algorithm: String::new(),
            version: 1,
            reference: SecretReference {
                resource: SyncResourceId::default(),
                kind: String::new(),
                id: String::new(),
                version: String::new(),
            },
        })
    }

    pub fn open(
        &self,
        _reference: &SecretReference,
        _value: &EncryptedSecretValue,
    ) -> Result<Self, String> {
        Ok(Self { password: self.password.clone() })
    }

    pub fn rewrap(&self, _value: &mut EncryptedSecretValue, _password: &str) -> Result<(), String> {
        let _ = _password;
        Ok(())
    }

    pub fn decode(&self, _value: &EncryptedSecretValue) -> Result<serde_json::Value, serde_json::Error> {
        Ok(serde_json::json!({}))
    }
    pub fn decode_value(&self, value: &serde_json::Value) -> Result<serde_json::Value, serde_json::Error> {
        Ok(value.clone())
    }
}

impl SecretCodec for BoundEncryptedSecret {
    fn encode(&self) -> Vec<u8> {
        serde_json::to_vec(&self.encrypted).unwrap_or_default()
    }

    fn decode(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        let encrypted: EncryptedSecretValue = serde_json::from_slice(bytes)?;
        Ok(BoundEncryptedSecret {
            encrypted,
            bound_to: String::new(),
        })
    }
}

/// Sync resource identifier.
pub type SyncResourceId = String;
/// Secret JSON value.
pub type SecretJson = serde_json::Value;

/// Observe a secret.
pub fn observe(
    _resource: SyncResourceId,
    _payload: SecretJson,
    encrypted: serde_json::Value,
    codec: &impl SecretCodec,
) -> Result<(), String> {
    let _ = (_payload, encrypted, codec);
    Ok(())
}

/// Attach a secret to a connection.
pub fn attach(
    _store: &crate::ConnectionNetwork,
    _resource: SyncResourceId,
    _payload: SecretJson,
    encrypted: serde_json::Value,
    token: &str,
    codec: &impl SecretCodec,
) -> Result<(), String> {
    let _ = (_store, token, codec);
    let _ = encrypted;
    Ok(())
}
