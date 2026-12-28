use std::io::{Read, Write};

use riftterm_core::{PortableSnapshotError, RawPortableSnapshot, SecretString};
use serde::{Deserialize, Serialize};

const HELPER_ARG: &str = "--riftterm-cloud-snapshot-decode-helper";
const MAX_CIPHERTEXT_BYTES: usize = 64 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct DecodeReply {
    snapshot: RawPortableSnapshot,
    source_payload_hash: Option<String>,
}

pub fn run_cloud_snapshot_decode_helper_if_requested() -> Option<i32> {
    if std::env::args_os().nth(1).as_deref() != Some(std::ffi::OsStr::new(HELPER_ARG)) {
        return None;
    }
    Some(match decode_from_stdin() {
        Ok(()) => 0,
        Err(_) => 1,
    })
}

fn decode_from_stdin() -> Result<(), Box<dyn std::error::Error>> {
    let mut stdin = std::io::stdin().lock();
    let mut password_len = [0; 4];
    stdin.read_exact(&mut password_len)?;
    let password_len = u32::from_le_bytes(password_len) as usize;
    if password_len == 0 || password_len > 4_096 {
        return Err("invalid password length".into());
    }
    let mut password = vec![0; password_len];
    stdin.read_exact(&mut password)?;
    let password = SecretString::new(String::from_utf8(password)?);
    let mut ciphertext_len = [0; 8];
    stdin.read_exact(&mut ciphertext_len)?;
    let ciphertext_len = u64::from_le_bytes(ciphertext_len) as usize;
    if !(13..=MAX_CIPHERTEXT_BYTES).contains(&ciphertext_len) {
        return Err("invalid ciphertext length".into());
    }
    let mut ciphertext = vec![0; ciphertext_len];
    stdin.read_exact(&mut ciphertext)?;
    let mut stdout = std::io::stdout().lock();
    match crate::decode_encrypted_raw_portable_snapshot(&ciphertext, password.expose_secret()) {
        Ok(snapshot) => {
            let reply = DecodeReply {
                source_payload_hash: snapshot.source_payload_hash.clone(),
                snapshot,
            };
            let bytes = serde_json::to_vec(&reply)?;
            stdout.write_all(&[0])?;
            stdout.write_all(&(bytes.len() as u64).to_le_bytes())?;
            stdout.write_all(&bytes)?;
        }
        Err(PortableSnapshotError::Decrypt { .. }) => stdout.write_all(&[1])?,
        Err(PortableSnapshotError::MissingMasterPassword) => stdout.write_all(&[2])?,
        Err(PortableSnapshotError::UnsupportedEncryptionVersion(version)) => {
            stdout.write_all(&[4, version])?
        }
        Err(PortableSnapshotError::InvalidEncryptionEnvelope) => stdout.write_all(&[5])?,
        Err(PortableSnapshotError::UnsupportedVersion(version)) => {
            stdout.write_all(&[6])?;
            stdout.write_all(&version.to_le_bytes())?;
        }
        Err(_) => stdout.write_all(&[3])?,
    }
    stdout.flush()?;
    Ok(())
}
