//! Minimal plugin feature state — independent of riftterm-plugin-host.
//! Provides the panel entity and shutdown hook; the plugins activity bar entry
//! is removed so this module is effectively a no-op placeholder.

use crate::features::RiftTermApp;
use gpui::{AppContext, Entity, Context, WeakEntity};

/// A simple plugin panel placeholder for the feature state.
pub(crate) struct PluginPanel;

impl PluginPanel {
    pub fn cancel(&mut self, _cx: &mut gpui::Context<Self>) {
        let _ = _cx;
    }
}

/// Process entity placeholder for the activity bar.
pub(crate) struct PluginProcess;

impl PluginProcess {
    pub fn empty() -> Self {
        Self
    }
    pub fn service(&self) -> Option<()> {
        None
    }
}

/// The plugin feature state that holds the panel.
pub(in crate::features) struct PluginFeatureState {
    // Keep the editing state alive when the side panel is hidden or moved.
    pub panel: Entity<PluginPanel>,
}

impl PluginFeatureState {
    pub fn new(
        _app: WeakEntity<RiftTermApp>,
        _process: Entity<PluginProcess>,
        cx: &mut Context<RiftTermApp>,
    ) -> Self {
        let panel = cx.new(|_| PluginPanel);
        Self { panel }
    }

    pub fn shutdown(&mut self, cx: &mut Context<RiftTermApp>) {
        let _ = cx;
        let _ = self.panel;
    }
}
