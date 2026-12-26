use crate::models::HeaderStatusMode;

/// Support is independent of connection readiness and of probe results.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ToolbarCapabilities {
    pub host: bool,
    pub accelerators: bool,
    pub host_available: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::features) struct SessionToolbarContext {
    pub(super) session_id: Option<String>,
    pub(super) capabilities: ToolbarCapabilities,
    pub(super) preferred_mode: HeaderStatusMode,
    pub(super) visible: bool,
}

impl SessionToolbarContext {
    pub(super) fn supports_mode(&self, mode: HeaderStatusMode) -> bool {
        match mode {
            HeaderStatusMode::Session | HeaderStatusMode::DateTime => true,
            HeaderStatusMode::Resources | HeaderStatusMode::Host => self.capabilities.host,
            HeaderStatusMode::Gpu | HeaderStatusMode::Npu => self.capabilities.accelerators,
        }
    }

    pub(super) fn mode_enabled(&self, mode: HeaderStatusMode) -> bool {
        self.supports_mode(mode)
            && (matches!(mode, HeaderStatusMode::Session | HeaderStatusMode::DateTime)
                || self.capabilities.host_available)
    }

    pub(in crate::features) fn effective_mode(&self) -> HeaderStatusMode {
        if self.mode_enabled(self.preferred_mode) {
            self.preferred_mode
        } else {
            HeaderStatusMode::Session
        }
    }

    pub(in crate::features) fn displays(&self, mode: HeaderStatusMode) -> bool {
        self.visible && self.effective_mode() == mode
    }
}
