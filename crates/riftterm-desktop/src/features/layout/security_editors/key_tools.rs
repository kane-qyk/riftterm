use gpui::{AnyElement, Context, Entity, Window, div, prelude::*, px, rgb};
use riftterm_core::SecretString;
use riftterm_transport::ssh_keys::{SshKeyAlgorithm, SshPrivateKeyFormat};
use riftterm_ui::{
    RiftButton, RiftButtonVariant, RiftCheckbox, RiftDialogWindowExt as _, RiftInputShell,
    RiftInputState, RiftScrollable, RiftSelectableText, RiftTabItem, RiftTabs,
};
use rust_i18n::t;

use crate::features::RiftTermApp;

impl RiftTermApp {
    pub(in crate::features) fn key_tools_view(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(state) = self.security.key_tools.as_ref() else {
            return div().into_any_element();
        };
        let palette = self.theme_palette();
        let busy = state.busy;
        let generating = state.generating();
        let protected = !SecretString::from(state.password.read(cx).value(cx)).is_empty();
        let field = |id: &'static str, label: String, input: &Entity<RiftInputState>| {
            div().w_full().flex().flex_col().gap_1().child(label).child(
                div()
                    .w_full()
                    .h(px(32.))
                    .child(RiftInputShell::new(id, input).height(px(32.))),
            )
        };
        let mut body = div()
            .id("ssh-key-tools")
            .flex()
            .flex_col()
            .w_full()
            .gap_2()
            .max_h(px(
                (f32::from(window.viewport_size().height) - 180.).clamp(120., 540.)
            ))
            .overflow_y_scrollbar()
            .text_xs()
            .text_color(rgb(palette.text));
        if generating {
            let rsa = state.algorithm != SshKeyAlgorithm::Ed25519;
            body = body
                .child(field(
                    "ssh-name",
                    t!("settings.keyName").into_owned(),
                    &state.name,
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            RiftTabs::new("ssh-algorithm")
                                .items(
                                    ["Ed25519", "RSA"].map(|s| RiftTabItem::new(s).disabled(busy)),
                                )
                                .selected_index(usize::from(rsa))
                                .on_select(cx.listener(|app, index, _, cx| {
                                    if let Some(s) = &mut app.security.key_tools {
                                        s.algorithm = if *index == 0 {
                                            SshKeyAlgorithm::Ed25519
                                        } else {
                                            SshKeyAlgorithm::Rsa3072
                                        };
                                        cx.notify();
                                    }
                                })),
                        )
                        .when(rsa, |row| {
                            row.child(
                                RiftTabs::new("ssh-bits")
                                    .items(
                                        ["3072", "4096"]
                                            .map(|s| RiftTabItem::new(s).disabled(busy)),
                                    )
                                    .selected_index(usize::from(
                                        state.algorithm == SshKeyAlgorithm::Rsa4096,
                                    ))
                                    .on_select(cx.listener(|app, index, _, cx| {
                                        if let Some(s) = &mut app.security.key_tools {
                                            s.algorithm = if *index == 0 {
                                                SshKeyAlgorithm::Rsa3072
                                            } else {
                                                SshKeyAlgorithm::Rsa4096
                                            };
                                            cx.notify();
                                        }
                                    })),
                            )
                        }),
                )
                .child(field(
                    "ssh-comment",
                    t!("securityAuth.keyComment").into_owned(),
                    &state.comment,
                ))
                .child(field(
                    "ssh-password",
                    t!("settings.passphrase").into_owned(),
                    &state.password,
                ));
            if protected {
                body = body
                    .child(field(
                        "ssh-confirm",
                        t!("securityAuth.confirmKeyPassword").into_owned(),
                        &state.confirm,
                    ))
                    .child(
                        RiftCheckbox::new("ssh-remember")
                            .label(t!("securityAuth.rememberKeyPassword"))
                            .checked(state.remember)
                            .disabled(busy)
                            .on_click(cx.listener(|app, _, _, cx| {
                                if let Some(s) = &mut app.security.key_tools {
                                    s.remember = !s.remember;
                                    cx.notify();
                                }
                            })),
                    );
            }
            body = body.child(
                RiftCheckbox::new("ssh-file")
                    .label(t!("securityAuth.alsoSaveKey"))
                    .checked(state.save_file)
                    .disabled(busy)
                    .on_click(cx.listener(|app, _, _, cx| {
                        if let Some(s) = &mut app.security.key_tools {
                            s.save_file = !s.save_file;
                            cx.notify();
                        }
                    })),
            );
        } else if let Some(summary) = &state.summary {
            let algorithm = match state.algorithm {
                SshKeyAlgorithm::Ed25519 => "Ed25519",
                SshKeyAlgorithm::Rsa3072 => "RSA 3072",
                SshKeyAlgorithm::Rsa4096 => "RSA 4096",
            };
            let public = summary.public.clone();
            body = body
                .child(t!("securityAuth.keyGenerated"))
                .child(format!("{} · {algorithm}", summary.name))
                .child(RiftSelectableText::new(
                    "ssh-fingerprint",
                    summary.fingerprint.clone(),
                ))
                .child(
                    div()
                        .id("ssh-key-preview")
                        .max_h(px(104.))
                        .overflow_y_scrollbar()
                        .rounded_md()
                        .p_2()
                        .bg(rgb(palette.input))
                        .child(RiftSelectableText::new("ssh-public", public.clone())),
                )
                .child(
                    RiftButton::new("ssh-copy", t!("securityAuth.copyPublicKey"))
                        .form_control()
                        .on_click(cx.listener(move |app, _, window, cx| {
                            app.copy_text_with_feedback_at(
                                Some(window.window_handle()),
                                "copy-public-key",
                                public.clone(),
                                cx,
                            );
                        })),
                );
        } else if let Some(target) = &state.target {
            body = body.child(target.name.clone());
        }
        if !generating || state.save_file {
            let mut formats = vec![
                (SshPrivateKeyFormat::OpenSsh, "OpenSSH".to_string()),
                (SshPrivateKeyFormat::Pkcs8Pem, "PKCS#8 PEM".to_string()),
            ];
            if !generating {
                formats.insert(
                    0,
                    (
                        SshPrivateKeyFormat::Original,
                        t!("securityAuth.originalKey").into_owned(),
                    ),
                );
            }
            let index = formats
                .iter()
                .position(|(f, _)| *f == state.format)
                .unwrap_or_default();
            body = body.child(t!("securityAuth.privateFormat")).child(
                RiftTabs::new("ssh-format")
                    .items(
                        formats
                            .iter()
                            .map(|(_, s)| RiftTabItem::new(s.clone()).disabled(busy)),
                    )
                    .selected_index(index)
                    .on_select(cx.listener(move |app, index: &usize, _, cx| {
                        if let Some(s) = &mut app.security.key_tools {
                            s.format = formats[*index].0;
                            if s.retry.take().is_some() {
                                s.password.update(cx, |input, cx| input.discard_content(cx));
                            }
                            s.error = None;
                            s.exported = false;
                            cx.notify();
                        }
                    })),
            );
            if !generating || !protected {
                body = body.child(
                    div()
                        .text_color(rgb(palette.text_muted))
                        .child(t!("securityAuth.keyFileWarning")),
                );
            }
        }
        if state.retry.is_some() {
            body = body.child(field(
                "ssh-unlock",
                t!("securityAuth.passphrase").into_owned(),
                &state.password,
            ));
        }
        if let Some(error) = &state.error {
            body = body.child(div().text_color(rgb(palette.danger)).child(error.clone()));
        } else if state.exported {
            body = body.child(t!("securityAuth.fileSaved"));
        }
        let buttons =
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .justify_end()
                .child(
                    RiftButton::new(
                        "ssh-close",
                        if generating {
                            t!("common.cancel")
                        } else {
                            t!("common.close")
                        },
                    )
                    .form_control()
                    .on_click(cx.listener(|app, _, window, cx| {
                        app.security.key_tools = None;
                        window.close_rift_dialog(cx);
                        cx.notify();
                    })),
                )
                .when(!generating, |row| {
                    row.child(
                        RiftButton::new("ssh-export-public", t!("securityAuth.exportPublic"))
                            .form_control()
                            .disabled(busy)
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.submit_key_tools(true, window, cx)
                            })),
                    )
                })
                .child(
                    RiftButton::new(
                        "ssh-submit",
                        if generating {
                            t!("securityAuth.generateSave")
                        } else {
                            t!("securityAuth.exportPrivate")
                        },
                    )
                    .form_control()
                    .variant(RiftButtonVariant::Primary)
                    .loading(busy)
                    .disabled(busy)
                    .on_click(
                        cx.listener(|app, _, window, cx| app.submit_key_tools(false, window, cx)),
                    ),
                );
        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .child(body)
            .child(buttons)
            .into_any_element()
    }
}
