mod policy;
mod view;

#[cfg(test)]
mod tests;

use riftterm_core::models::ssh_runtime::SshRuntimeMode;

use crate::features::RiftTermApp;
use crate::models::{HeaderStatusMode, SessionLaunchConfig, WorkspaceTabId};

use policy::{SessionToolbarContext, ToolbarCapabilities};

impl RiftTermApp {
    /// Derive from the focused pane, never from the tab root or a cached toolbar owner.
    pub(in crate::features) fn session_toolbar_context(&self) -> SessionToolbarContext {
        let mut context = SessionToolbarContext {
            session_id: None,
            capabilities: ToolbarCapabilities::default(),
            preferred_mode: HeaderStatusMode::from_setting(
                &self.settings.summary().ui_header_status_mode,
            ),
            visible: self.settings.summary().ui_header_status_visible,
        };
        if self.session.start_has_active_pending()
            || self.session.start_has_active_failed()
            || self
                .active_workspace_tab()
                .is_some_and(|tab| !WorkspaceTabId::from_layout_key(&tab).is_session())
        {
            return context;
        }
        let Some(id) = self.session.active_id() else {
            return context;
        };
        let Some(metadata) = self.session.metadata(id) else {
            return context;
        };
        context.session_id = Some(id.to_string());
        let pending =
            self.session.session_is_busy(id) || self.session.start_reconnect_is_pending(id);
        let local = matches!(metadata.launch_config, SessionLaunchConfig::Local(_));
        let host = local
            || (matches!(
                metadata.launch_config,
                SessionLaunchConfig::Ssh(_)
                    | SessionLaunchConfig::Mosh(_)
                    | SessionLaunchConfig::Et(_)
            ) && metadata.ssh_runtime_mode() == Some(SshRuntimeMode::Standard)
                && metadata
                    .ssh_config
                    .as_ref()
                    .is_some_and(|config| config.remote_stats_enabled()));
        context.capabilities.host = host;
        context.capabilities.accelerators = host && !(local && cfg!(windows));
        context.capabilities.host_available = host && !metadata.disconnected && !pending;
        context
    }
}
