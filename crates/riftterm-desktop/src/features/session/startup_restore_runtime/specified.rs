use gpui::{Context, Window};
use riftterm_core::RestorableOpenTab;
use riftterm_core::connection_tree::catalog;
use riftterm_core::models::connection::ConnectionType;
use riftterm_core::models::startup::{plan_startup, supports_automatic_start};

use crate::features::RiftTermApp;

impl RiftTermApp {
    pub(super) fn start_specified_sessions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let connections = self.connection_state.connections();
        let nodes = catalog(self.connection_state.groups(), connections);
        let plan = plan_startup(&self.settings.summary().startup_targets, &nodes);
        let mut skipped = plan.unavailable_targets.len();
        let mut tabs = Vec::new();
        for id in plan.connection_ids {
            let Some(connection) = connections.iter().find(|connection| connection.id == id) else {
                continue;
            };
            if !supports_automatic_start(&connection.config) {
                skipped += 1;
                continue;
            }
            let session_type = match &connection.config {
                ConnectionType::Ssh { .. } => "SSH",
                ConnectionType::Et { .. } => "ET",
                ConnectionType::Mosh { .. } => "Mosh",
                ConnectionType::LocalTerminal { .. } => "Local",
                ConnectionType::Telnet { .. } => "Telnet",
                ConnectionType::Serial { .. } => "Serial",
                ConnectionType::Rdp { .. } => "RDP",
                ConnectionType::Vnc { .. } => "VNC",
                ConnectionType::Spice { .. } => "SPICE",
                ConnectionType::Adb { device, .. } => {
                    if device.is_mtp() {
                        "adb_files"
                    } else {
                        "adb_shell"
                    }
                }
                ConnectionType::Ftp { .. } => "ftp",
                ConnectionType::Browser { .. } => "browser",
            };
            tabs.push(RestorableOpenTab::with_leaf_root(
                connection.name.clone(),
                session_type,
                Some(id),
                None,
                None,
            ));
        }
        self.stores.startup_restore.update(cx, |store, _| {
            store.begin_specified(skipped);
            store.set_queue(tabs);
            store.request_focus_handoff();
        });
        // A preset contains connection references only. Old pane indexes cannot
        // describe it, even if the user changes the setting while jobs are running.
        self.shell.complete_terminal_windows_restore();
        self.shell.set_workspace_pane_layout_restored(true);
        self.pump_startup_restore_queue(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::supports_automatic_start;

    // Startup restore cannot queue a removed-type entry: both restore callers
    // (start_specified_sessions above and settings/workspace/startup.rs) skip
    // connections whose `supports_automatic_start` is false. This pins the
    // predicate for the frozen removed-type records; the full end-to-end
    // restore test stays dropped per the escape clause recorded in
    // dispatch/tests.rs.
    #[test]
    fn startup_restore_skips_removed_session_entries() {
        let config = |json: serde_json::Value| {
            serde_json::from_value::<riftterm_core::SavedConnection>(json).unwrap()
        };
        for fixture in [
            serde_json::json!({
                "id": "rdp-1", "name": "Windows host", "type": "rdp", "host": "192.168.1.20"
            }),
            serde_json::json!({
                "id": "vnc-1", "name": "Remote X", "type": "vnc", "host": "192.168.1.30"
            }),
            serde_json::json!({
                "id": "spice-1", "name": "Virtualized host", "type": "spice",
                "endpoint": {"host": "spice.example.test"}
            }),
            serde_json::json!({
                "id": "browser-1", "name": "Browser console", "type": "browser",
                "url": "https://console.example.test"
            }),
            serde_json::json!({
                "id": "adb-1", "name": "Android device", "type": "adb",
                "device": {"kind": "tcp", "host": "127.0.0.1", "port": 5555}
            }),
        ] {
            assert!(
                !supports_automatic_start(&config(fixture).config),
                "a removed connection type must not be restored on the next launch"
            );
        }
        let ssh = config(serde_json::json!({
            "id": "ssh-1", "name": "Linux", "type": "ssh", "host": "10.0.0.1"
        }));
        assert!(supports_automatic_start(&ssh.config));
    }
}
