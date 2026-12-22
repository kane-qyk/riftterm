use std::rc::Rc;

use gpui::{App, Entity, FontWeight, IntoElement, Window, div, prelude::*, rgb};
use riftterm_ui::questionnaire::{
    RiftQuestionnaire, RiftQuestionnaireLabels, RiftQuestionnaireState,
};
use riftterm_ui::{RiftButton, RiftButtonVariant, ThemePalette};
use rust_i18n::t;

pub type CancelQuestionnaireHandler = Rc<dyn Fn(&mut Window, &mut App)>;

pub fn native_questionnaire_card(
    palette: ThemePalette,
    state: &Entity<RiftQuestionnaireState>,
    on_cancel: CancelQuestionnaireHandler,
) -> impl IntoElement {
    div()
        .id("ai-native-questionnaire")
        .debug_selector(|| "ai-native-questionnaire".into())
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_3()
        .p_2()
        .rounded_md()
        .border_1()
        .border_color(rgb(palette.border))
        .bg(rgb(palette.surface))
        .text_size(riftterm_ui::typography::UI_COMPACT_REMS)
        .child(
            div()
                .text_color(rgb(palette.text_muted))
                .font_weight(FontWeight(600.))
                .child(t!("ai.harness.waitingForUser")),
        )
        .child(
            RiftQuestionnaire::new(state)
                .labels(RiftQuestionnaireLabels {
                    previous: t!("common.previous").into(),
                    next: t!("common.next").into(),
                    submit: t!("ai.harness.submitAnswers").into(),
                    required: t!("ai.harness.answerPlaceholder").into(),
                })
                .child(
                    RiftButton::new("agent-answer-cancel", t!("ai.harness.cancelRun"))
                        .small()
                        .variant(RiftButtonVariant::Ghost)
                        .on_click(move |_, window, cx| on_cancel(window, cx)),
                ),
        )
}
