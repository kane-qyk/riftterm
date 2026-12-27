use crate::features::RiftTermApp;
use rust_i18n::t;

impl RiftTermApp {

    /// Reasons the settings draft must not be persisted right now.
    ///
    /// The master-password case is the one the report cares about: enabling the
    /// switch with no stored password and no draft leaves nothing to save, so the
    /// post-apply rebase which reads `has_master_password` from disk would turn the
    /// switch back off. Block instead of silently reverting.
    pub(in crate::features) fn pending_settings_validation_error(&self) -> Option<String> {
        let settings = self.settings.summary();
        if riftterm_core::terminal::connection_input::parse_shell_args(
            settings.default_local_shell_args.expose_secret(),
        )
        .is_err()
        {
            return Some(t!("dialog.shellArgsUnclosedQuote").to_string());
        }
        if let Some(error) = self.ai_provider_validation_error() {
            return Some(error);
        }
        if let Some(error) = self.ai.agent_settings_validation_error() {
            return Some(error);
        }
        let master_password = self.settings.master_password();
        if master_password.enabled
            && !self.settings.summary().has_master_password
            && master_password.draft.is_empty()
        {
            return Some(t!("settings.masterPasswordEnterBeforeEnabling").to_string());
        }
        None
    }
}

