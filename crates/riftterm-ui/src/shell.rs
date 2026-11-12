//! 应用主外壳：主窗口 + 侧边栏 + 标签页 + 状态栏

use gpui::{Action, App, ElementId, InteractiveElement, ParentElement, Render, Styled, Window, px};

/// 切换侧边栏动作
#[derive(Debug, Clone, PartialEq, Action)]
pub struct ToggleSidebar;

/// 关闭标签动作
#[derive(Debug, Clone, PartialEq, Action)]
pub struct CloseTab;

/// 新建标签动作
#[derive(Debug, Clone, PartialEq, Action)]
pub struct NewTab;

/// 应用外壳组件
#[derive(Clone)]
pub struct AppShell {
    pub sidebar_visible: bool,
    pub sidebar_width: f64,
    pub active_tab: usize,
    pub tab_count: usize,
    /// 当前显示的面板（0=终端, 1=SFTP）
    pub active_panel: u8,
    /// 会话标签名称列表
    pub tab_names: Vec<String>,
    /// 会话连接状态
    pub tab_states: Vec<SessionTabState>,
}

/// 会话标签状态
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SessionTabState {
    /// 空闲，等待连接
    Idle,
    /// 正在连接
    Connecting,
    /// 已连接
    Connected,
    /// 已关闭
    Closed,
}

impl AppShell {
    pub fn new(_window: &mut Window, _app: &mut App) -> Self {
        Self {
            sidebar_visible: true,
            sidebar_width: 240.0,
            active_tab: 0,
            tab_count: 1,
            active_panel: 0,
            tab_names: vec!["Local Shell".to_string()],
            tab_states: vec![SessionTabState::Connected],
        }
    }

    /// 注册快捷键并绑定实际动作
    pub fn register_bindings(window: &mut Window) {
        window.on_key_event::<gpui::KeyDownEvent>(|event, _phase, _window, cx| {
            let key = event.keystroke.key.as_str();
            match key {
                "ctrl-b" => {
                    cx.dispatch_action(&ToggleSidebar);
                }
                "ctrl-w" => {
                    cx.dispatch_action(&CloseTab);
                }
                "ctrl-shift-t" => {
                    cx.dispatch_action(&NewTab);
                }
                _ => {}
            }
        });
    }

    /// 切换侧边栏可见性
    pub fn toggle_sidebar(&mut self) {
        self.sidebar_visible = !self.sidebar_visible;
    }

    /// 切换标签页
    pub fn switch_tab(&mut self, index: usize) {
        if index < self.tab_count {
            self.active_tab = index;
        }
    }

    /// 创建新标签页
    pub fn add_tab(&mut self, name: &str) {
        self.tab_names.push(name.to_string());
        self.tab_states.push(SessionTabState::Idle);
        self.tab_count += 1;
        self.active_tab = self.tab_count - 1;
    }

    /// 关闭标签页
    pub fn close_tab(&mut self, index: usize) {
        if self.tab_count <= 1 {
            return;
        }
        self.tab_names.remove(index);
        self.tab_states.remove(index);
        self.tab_count -= 1;
        if index <= self.active_tab && self.active_tab > 0 {
            self.active_tab -= 1;
        }
    }

    /// 设置标签连接状态
    pub fn set_tab_state(&mut self, index: usize, state: SessionTabState) {
        if index < self.tab_states.len() {
            self.tab_states[index] = state;
        }
    }

    /// 切换面板（终端 / SFTP）
    pub fn toggle_panel(&mut self) {
        self.active_panel = if self.active_panel == 0 { 1 } else { 0 };
    }

    /// 获取当前活跃会话名称
    pub fn active_tab_name(&self) -> &str {
        &self.tab_names[self.active_tab]
    }

    /// 获取当前活跃会话状态
    pub fn active_tab_state(&self) -> SessionTabState {
        self.tab_states[self.active_tab]
    }
}

impl Render for AppShell {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let sidebar_w = gpui::px(self.sidebar_width as f32);
        let main_w = if self.sidebar_visible {
            gpui::px(1200.0)
        } else {
            gpui::px(1440.0)
        };

        // 标签行
        let mut tab_children = gpui::div().flex().items_center().gap_1().px_2().py_1();
        for i in 0..self.tab_count {
            let name = self.tab_names[i].clone();
            let state = self.tab_states[i];
            let is_active = i == self.active_tab;
            let is_connected = state == SessionTabState::Connected;
            let is_connecting = state == SessionTabState::Connecting;

            let tab = gpui::div()
                .cursor_pointer()
                .px_3()
                .py_1()
                .rounded(gpui::px(2.0))
                .text_size(px(12.0))
                .bg(if is_active {
                    gpui::hsla(0.067, 0.3, 0.25, 1.0)
                } else {
                    gpui::hsla(0.067, 0.0, 0.0, 0.0)
                })
                .text_color(if is_active {
                    gpui::hsla(0.0, 0.0, 0.95, 1.0)
                } else {
                    gpui::hsla(0.0, 0.0, 0.7, 1.0)
                })
                .border_b(if is_active {
                    gpui::px(0.0)
                } else {
                    gpui::px(1.0)
                })
                .border_color(gpui::hsla(0.667, 0.0, 0.341, 0.3))
                .hover(|style| {
                    style.bg(gpui::hsla(0.067, 0.3, 0.35, 1.0))
                });

            tab_children = tab_children.child(tab);
        }

        // 面板内容指示器
        let panel_label = if self.active_panel == 0 {
            "Terminal"
        } else {
            "SFTP"
        };

        // 状态栏
        let status_text = format!(
            "{}  •  {} × {}  •  {}",
            panel_label,
            24, // rows (固定)
            80, // cols (固定)
            "Connected",
        );

        gpui::div()
            .flex()
            .flex_row()
            .w_full()
            .h_full()
            .bg(gpui::hsla(0.067, 0.0, 0.125, 1.0))
            .child(
                // 侧边栏区域（可隐藏）
                gpui::div()
                    .w(sidebar_w)
                    .h_full()
                    .overflow_hidden()
                    .bg(gpui::hsla(0.067, 0.0, 0.08, 1.0))
                    .border_r_1()
                    .border_color(gpui::hsla(0.667, 0.0, 0.341, 0.3))
                    .child(self.render_sidebar_content()),
            )
            .child(
                gpui::div()
                    .flex()
                    .flex_col()
                    .w(main_w)
                    .h_full()
                    .overflow_hidden()
                    .child(tab_children)
                    .child(
                        // 主面板内容（终端 / SFTP 切换）
                        gpui::div()
                            .flex()
                            .flex_1()
                            .overflow_hidden()
                            .bg(gpui::hsla(0.067, 0.0, 0.125, 1.0))
                            .child(self.render_panel_content()),
                    )
                    .child(
                        // 状态栏
                        gpui::div()
                            .w_full()
                            .h(px(24.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_3()
                            .bg(gpui::hsla(0.667, 0.0, 0.341, 0.08))
                            .border_t_1()
                            .border_color(gpui::hsla(0.667, 0.0, 0.341, 0.3))
                            .text_size(px(11.0))
                            .text_color(gpui::hsla(0.0, 0.0, 0.6, 1.0))
                            .child(format!("📍 {}", self.active_tab_name()))
                            .child(format!("  {} /  {} × {}  |  🔑 Ctrl+B  🔘 Ctrl+W  🔗 Ctrl+Shift+T", panel_label, 24, 80)),
                    ),
            )
    }
}

impl AppShell {
    /// 渲染侧边栏内容
    fn render_sidebar_content(&self) -> gpui::Div {
        gpui::div()
            .flex()
            .flex_col()
            .h_full()
            .overflow_hidden()
            .child(
                // 会话标题
                gpui::div()
                    .w_full()
                    .h(px(32.0))
                    .bg(gpui::hsla(0.667, 0.0, 0.341, 0.1))
                    .border_b_1()
                    .border_color(gpui::hsla(0.667, 0.0, 0.341, 0.5))
                    .flex()
                    .items_center()
                    .px_3()
                    .text_size(px(11.0))
                    .text_color(gpui::hsla(0.0, 0.0, 0.6, 1.0))
                    .child("SESSIONS"),
            )
            .child(self.render_sessions())
            .child(self.render_panel_toggle())
    }

    /// 渲染会话列表
    fn render_sessions(&self) -> gpui::Div {
        let mut children = gpui::div()
            .flex()
            .flex_col()
            .overflow_hidden()
            .flex_1();

        for i in 0..self.tab_count {
            let name = &self.tab_names[i];
            let state = self.tab_states[i];
            let is_active = i == self.active_tab;
            let is_connected = state == SessionTabState::Connected;
            let is_connecting = state == SessionTabState::Connecting;

            // 连接状态指示器颜色
            let status_color = if is_connected {
                gpui::hsla(0.5, 0.6, 0.5, 1.0)
            } else if is_connecting {
                gpui::hsla(0.1, 0.8, 0.6, 1.0)
            } else {
                gpui::hsla(0.0, 0.0, 0.4, 1.0)
            };

            let session_item = gpui::div()
                .w(px(240.0))
                .h(px(30.0))
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .py_1()
                .cursor_pointer()
                .bg(if is_active {
                    gpui::hsla(0.667, 0.0, 0.459, 0.2)
                } else {
                    gpui::hsla(0.0, 0.0, 0.0, 0.0)
                })
                .border_l_2()
                .border_color(if is_active { status_color } else { gpui::hsla(0.0, 0.0, 0.0, 0.0) })
                .hover(|style| {
                    style.bg(gpui::hsla(0.667, 0.0, 0.459, 0.15))
                })
                .child(
                    gpui::div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_size(px(12.0))
                        .text_color(if is_active {
                            gpui::hsla(0.0, 0.0, 0.95, 1.0)
                        } else {
                            gpui::hsla(0.0, 0.0, 0.75, 1.0)
                        })
                        .child(if is_connected {
                            "✓ ".to_string()
                        } else if is_connecting {
                            "↻ ".to_string()
                        } else {
                            "○ ".to_string()
                        })
                        .child(name.clone()),
                )
                .child(
                    gpui::div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(status_color),
                );

            children = children.child(session_item);
        }

        // New Session 按钮
        children = children.child(
            gpui::div()
                .w(px(240.0))
                .h(px(32.0))
                .flex()
                .justify_center()
                .items_center()
                .cursor_pointer()
                .my_1()
                .text_size(px(12.0))
                .text_color(gpui::hsla(0.5, 0.6, 0.7, 1.0))
                .hover(|style| {
                    style.bg(gpui::hsla(0.667, 0.0, 0.459, 0.15))
                })
                .child("+ New Session"),
        );

        children
    }

    /// 渲染面板切换按钮
    fn render_panel_toggle(&self) -> gpui::Div {
        let label = if self.active_panel == 0 { "SFTP" } else { "Terminal" };
        gpui::div()
            .w(px(240.0))
            .h(px(32.0))
            .flex()
            .justify_center()
            .items_center()
            .cursor_pointer()
            .text_size(px(11.0))
            .text_color(gpui::hsla(0.667, 0.0, 0.6, 1.0))
            .border_t_1()
            .border_color(gpui::hsla(0.667, 0.0, 0.341, 0.3))
            .hover(|style| {
                style.bg(gpui::hsla(0.667, 0.0, 0.459, 0.1))
            })
            .child(format!("Switch to {}", label))
    }

    /// 渲染主面板内容
    fn render_panel_content(&self) -> gpui::Div {
        if self.active_panel == 0 {
            // 终端面板
            let theme = super::shell::AppTheme::default();
            gpui::div()
                .flex()
                .flex_col()
                .w_full()
                .h_full()
                .bg(theme.background)
                .border_1()
                .border_color(theme.border)
                .child(
                    gpui::div()
                        .w_full()
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(14.0))
                        .text_color(theme.foreground)
                        .child("Terminal Output"),
                )
        } else {
            // SFTP 面板
            let sftp = self.render_sftp_content();
            sftp
        }
    }

    /// 渲染 SFTP 面板内容
    fn render_sftp_content(&self) -> gpui::Div {
        let mut children = Vec::new();

        // 路径栏
        children.push(
            gpui::div()
                .w_full()
                .h(px(28.0))
                .bg(gpui::hsla(0.667, 0.0, 0.341, 0.1))
                .border_b_1()
                .border_color(gpui::hsla(0.667, 0.0, 0.341, 0.5))
                .flex()
                .items_center()
                .px_3()
                .text_size(px(12.0))
                .child("📂 /"),
        );

        // 文件列表
        let file_entries = vec![
            ("📁 .ssh", true, 0),
            ("📁 .config", true, 0),
            ("📁 tmp", true, 0),
            ("📄 authorized_keys", false, 174),
            ("📄 known_hosts", false, 324),
            ("📄 config", false, 892),
        ];

        for (name, is_dir, size) in file_entries {
            let bg = gpui::hsla(0.0, 0.0, 0.0, 0.0);
            children.push(
                gpui::div()
                    .w(px(320.0))
                    .h(px(24.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .py_1()
                    .px_3()
                    .cursor_pointer()
                    .bg(bg)
                    .hover(|style| {
                        style.bg(gpui::hsla(0.667, 0.0, 0.459, 0.15))
                    })
                    .child(
                        gpui::div()
                            .text_size(px(12.0))
                            .text_color(if is_dir {
                                gpui::hsla(0.0, 0.0, 0.7, 1.0)
                            } else {
                                gpui::hsla(0.0, 0.0, 0.0, 1.0)
                            })
                            .child(name.to_string()),
                    )
                    .child(
                        gpui::div()
                            .text_size(px(10.0))
                            .text_color(gpui::hsla(0.0, 0.0, 0.5, 1.0))
                            .child(format!("{} bytes", size)),
                    ),
            );
        }

        children.push(
            gpui::div()
                .w(px(320.0))
                .flex()
                .justify_center()
                .items_center()
                .py_2()
                .text_size(px(11.0))
                .text_color(gpui::hsla(0.0, 0.0, 0.5, 0.6))
                .child("Click a file to download"),
        );

        gpui::div()
            .w(px(320.0))
            .h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .children(children)
    }
}

/// 应用主题
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppTheme {
    pub background: gpui::Hsla,
    pub foreground: gpui::Hsla,
    pub cursor: gpui::Hsla,
    pub selection: gpui::Hsla,
    pub line: gpui::Hsla,
    pub border: gpui::Hsla,
}

impl Default for AppTheme {
    fn default() -> Self {
        Self {
            background: gpui::hsla(0.067, 0.0, 0.125, 1.0),
            foreground: gpui::hsla(0.0, 0.0, 0.831, 1.0),
            cursor: gpui::hsla(0.0, 0.0, 0.831, 1.0),
            selection: gpui::hsla(0.667, 0.0, 0.459, 0.3),
            line: gpui::hsla(0.667, 0.0, 0.341, 0.3),
            border: gpui::hsla(0.667, 0.0, 0.341, 0.5),
        }
    }
}
