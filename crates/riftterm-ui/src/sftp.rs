//! SFTP 文件视图

use gpui::{InteractiveElement, ParentElement, Render, Styled, Window, px};
use riftterm_sftp::FileEntry;

/// SFTP 文件视图
pub struct SFTPView {
    pub current_path: String,
    pub files: Vec<FileEntry>,
    pub loading: bool,
    pub error: Option<String>,
}

impl SFTPView {
    pub fn new() -> Self {
        Self {
            current_path: "/".to_string(),
            files: Vec::new(),
            loading: false,
            error: None,
        }
    }

    pub fn update_files(&mut self, files: Vec<FileEntry>) {
        self.files = files;
        self.loading = false;
    }

    pub fn set_loading(&mut self, loading: bool) {
        self.loading = loading;
    }

    pub fn set_error(&mut self, error: String) {
        self.error = Some(error);
        self.loading = false;
    }

    pub fn navigate_up(&mut self) {
        if self.current_path != "/" {
            self.current_path = self
                .current_path
                .rsplit_once('/')
                .map(|(head, _)| if head.is_empty() { "/".to_string() } else { head.to_string() })
                .unwrap_or_else(|| "/".to_string());
        }
    }

    fn render_file(&self, file: &FileEntry, index: usize) -> gpui::Div {
        let _ = index;
        let name_color = if file.is_dir {
            gpui::hsla(0.0, 0.0, 0.7, 1.0)
        } else {
            gpui::hsla(0.0, 0.0, 0.0, 1.0)
        };

        gpui::div()
            .w(px(300.0)).h(px(24.0))
            .flex().flex_nowrap().items_center().justify_between()
            .py_1().px_3().cursor_pointer()
            .hover(|style| style.bg(gpui::hsla(0.667, 0.0, 0.459, 0.2)))
            .child(
                gpui::div()
                    .flex().items_center().gap_1()
                    .text_color(name_color).text_size(px(12.0))
                    .child(if file.is_dir { "📁 " } else { "📄 " })
                    .child(file.name.clone()),
            )
            .child(
                gpui::div()
                    .text_color(gpui::hsla(0.0, 0.0, 0.5, 1.0))
                    .text_size(px(10.0))
                    .child(format!("{} bytes", file.size)),
            )
    }
}

impl Render for SFTPView {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let mut children = Vec::new();

        children.push(
            gpui::div()
                .w(px(300.0)).h(px(28.0))
                .bg(gpui::hsla(0.667, 0.0, 0.341, 0.1))
                .border_b_1().border_color(gpui::hsla(0.667, 0.0, 0.341, 0.5))
                .flex().items_center().px_2()
                .child(gpui::div().text_size(px(12.0)).child(format!("📂 {}", self.current_path))),
        );

        if self.loading {
            children.push(
                gpui::div()
                    .w(px(300.0)).h(px(200.0))
                    .flex().justify_center().items_center()
                    .child("Loading..."),
            );
        } else if let Some(ref error) = self.error {
            children.push(
                gpui::div()
                    .w(px(300.0)).h(px(200.0))
                    .flex().justify_center().items_center()
                    .text_color(gpui::hsla(0.0, 0.8, 0.5, 1.0))
                    .child(format!("Error: {}", error)),
            );
        } else {
            if self.files.is_empty() {
                children.push(
                    gpui::div()
                        .w(px(300.0)).h(px(200.0))
                        .flex().justify_center().items_center()
                        .text_color(gpui::hsla(0.0, 0.0, 0.5, 0.5))
                        .child("No files"),
                );
            } else {
                for (i, file) in self.files.iter().enumerate() {
                    children.push(self.render_file(file, i));
                }
            }
        }

        gpui::div()
            .w(px(320.0)).h(px(400.0))
            .flex().flex_col().overflow_hidden()
            .bg(gpui::hsla(0.067, 0.0, 0.125, 1.0))
            .children(children)
    }
}
