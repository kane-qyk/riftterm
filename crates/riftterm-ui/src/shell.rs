//! 应用主外壳：主窗口 + 侧边栏 + 标签页 + 状态栏

use gpui::{App, Window};

/// 应用外壳组件
pub struct AppShell {
    /// 侧边栏可见
    pub sidebar_visible: bool,
    /// 侧边栏宽度
    pub sidebar_width: f64,
    /// 活跃标签索引
    pub active_tab: usize,
}

impl AppShell {
    pub fn new(_window: &mut Window, _app: &mut App) -> Self {
        Self {
            sidebar_visible: true,
            sidebar_width: 240.0,
            active_tab: 0,
        }
    }

    /// 切换侧边栏
    pub fn toggle_sidebar(&mut self) {
        self.sidebar_visible = !self.sidebar_visible;
    }

    /// 切换标签
    pub fn switch_tab(&mut self, index: usize) {
        self.active_tab = index;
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
            background: gpui::Hsla::black(),
            foreground: gpui::Hsla::black(),
            cursor: gpui::Hsla::black(),
            selection: gpui::Hsla::black(),
            line: gpui::Hsla::black(),
            border: gpui::Hsla::black(),
        }
    }
}
