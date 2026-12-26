use rust_i18n::t;

use crate::features::RiftTermApp;
use crate::features::layout::title_bar::definition::{TitleMenuCommand, TitleMenuDefinition};
use crate::models::HeaderStatusMode;

impl RiftTermApp {
    pub(in crate::features::layout::title_bar) fn session_toolbar_menu_definitions(
        &self,
    ) -> Vec<TitleMenuDefinition> {
        let context = self.session_toolbar_context();
        HeaderStatusMode::ALL
            .into_iter()
            .filter(|mode| context.supports_mode(*mode))
            .map(|mode| {
                let enabled = context.mode_enabled(mode);
                let mut item = TitleMenuDefinition::action(t!(mode.i18n_key()))
                    .checked(context.visible && context.effective_mode() == mode)
                    .disabled(!enabled)
                    .command(TitleMenuCommand::SetHeaderStatus(mode));
                if !enabled {
                    item = item.status(
                        t!("headerStatus.temporarilyUnavailable"),
                        self.theme_palette().text_muted,
                    );
                }
                item
            })
            .collect()
    }
}
