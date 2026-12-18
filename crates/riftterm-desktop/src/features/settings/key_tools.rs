use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use gpui::{Entity, Subscription};
use riftterm_core::SshKey;
use riftterm_transport::ssh_keys::{SshKeyAlgorithm, SshPrivateKeyFormat};
use riftterm_ui::{RiftDialogHandle, RiftInputState};

pub(in crate::features) struct KeySummary {
    pub name: String,
    pub public: String,
    pub fingerprint: String,
}

pub(in crate::features) struct KeyTools {
    pub dialog: RiftDialogHandle,
    pub active: Arc<AtomicBool>,
    pub name: Entity<RiftInputState>,
    pub comment: Entity<RiftInputState>,
    pub password: Entity<RiftInputState>,
    pub confirm: Entity<RiftInputState>,
    pub _changes: Subscription,
    pub algorithm: SshKeyAlgorithm,
    pub format: SshPrivateKeyFormat,
    pub remember: bool,
    pub save_file: bool,
    pub busy: bool,
    pub error: Option<String>,
    pub exported: bool,
    pub summary: Option<KeySummary>,
    // Encrypted catalog snapshot. Never re-target an open export after a sync.
    pub target: Option<SshKey>,
    pub retry: Option<(bool, std::path::PathBuf)>,
}

impl KeyTools {
    pub(in crate::features) fn generating(&self) -> bool {
        self.target.is_none() && self.summary.is_none()
    }

    pub(in crate::features) fn file_name(&self, public: bool) -> String {
        let stem = if self.target.is_some() && self.summary.is_none() {
            "id_ssh"
        } else if self.algorithm == SshKeyAlgorithm::Ed25519 {
            "id_ed25519"
        } else {
            "id_rsa"
        };
        let ext = if public {
            ".pub"
        } else if self.format == SshPrivateKeyFormat::Pkcs8Pem {
            ".pem"
        } else {
            ""
        };
        format!("{stem}{ext}")
    }
}

impl Drop for KeyTools {
    fn drop(&mut self) {
        self.active.store(false, Ordering::Release);
    }
}
