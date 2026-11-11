//! 会话侧边栏

use gpui::{InteractiveElement, ParentElement, Render, Styled, Window, px};

pub struct SessionListItem {
    pub name: String,
    pub is_connected: bool,
    pub is_active: bool,
}

impl SessionListItem {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            is_connected: false,
            is_active: false,
        }
    }
}

pub struct Sidebar {
    sessions: Vec<SessionListItem>,
}

impl Sidebar {
    pub fn new() -> Self {
        Self { sessions: Vec::new() }
    }

    pub fn add_session(&mut self, name: &str) {
        self.sessions.push(SessionListItem::new(name));
    }

    pub fn remove_session(&mut self, index: usize) {
        self.sessions.remove(index);
    }

    fn render_session(&self, session: &SessionListItem) -> gpui::Div {
        let bg = if session.is_active {
            gpui::hsla(0.667, 0.0, 0.459, 0.3)
        } else {
            gpui::hsla(0.0, 0.0, 0.0, 0.0)
        };
        let border = if session.is_connected {
            gpui::hsla(0.5, 0.6, 0.5, 1.0)
        } else {
            gpui::hsla(0.0, 0.0, 0.0, 0.0)
        };

        gpui::div()
            .w(px(240.0)).h(px(36.0))
            .flex().items_center().justify_between()
            .px_3().py_1().cursor_pointer()
            .hover(|style| style.bg(gpui::hsla(0.667, 0.0, 0.459, 0.15)))
            .bg(bg)
            .border_l_2().border_color(border)
            .child(
                gpui::div()
                    .text_size(px(13.0))
                    .text_color(gpui::hsla(0.0, 0.0, 0.85, 1.0))
                    .child(session.name.clone()),
            )
            .child(
                gpui::div()
                    .w_2().h_2()
                    .rounded_full()
                    .bg(if session.is_connected {
                        gpui::hsla(0.5, 0.6, 0.5, 1.0)
                    } else {
                        gpui::hsla(0.0, 0.0, 0.0, 0.3)
                    }),
            )
    }
}

impl Render for Sidebar {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let mut children = Vec::new();

        children.push(
            gpui::div()
                .w(px(240.0)).h(px(32.0))
                .bg(gpui::hsla(0.667, 0.0, 0.341, 0.1))
                .border_b_1().border_color(gpui::hsla(0.667, 0.0, 0.341, 0.5))
                .flex().items_center().px_3()
                .text_size(px(11.0)).text_color(gpui::hsla(0.0, 0.0, 0.6, 1.0))
                .child("SESSIONS"),
        );

        for session in &self.sessions {
            children.push(self.render_session(session));
        }

        children.push(
            gpui::div()
                .w(px(240.0)).h(px(36.0))
                .flex().justify_center().items_center()
                .cursor_pointer().my_1()
                .hover(|style| style.bg(gpui::hsla(0.667, 0.0, 0.459, 0.15)))
                .text_size(px(12.0)).text_color(gpui::hsla(0.5, 0.6, 0.7, 1.0))
                .child("+ New Session"),
        );

        gpui::div()
            .w(px(240.0)).h(px(600.0))
            .flex().flex_col().overflow_hidden()
            .bg(gpui::hsla(0.067, 0.0, 0.08, 1.0))
            .children(children)
    }
}
