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
    /// 标签页数量
    pub tab_count: usize,
}

impl AppShell {
    pub fn new(_window: &mut Window, _app: &mut App) -> Self {
        Self {
            sidebar_visible: true,
            sidebar_width: 240.0,
            active_tab: 0,
            tab_count: 1,
        }
    }

    /// 注册快捷键
    pub fn register_bindings(window: &mut Window) {
        // 终端输入焦点时的快捷键
        window.on_key_event::<gpui::KeyDownEvent>(|event, _phase, _window, _app| {
            match event.keystroke.key.as_str() {
                "ctrl-b" => {
                    // 切换侧边栏
                    println!("Toggle sidebar");
                }
                "ctrl-w" => {
                    // 关闭标签
                    println!("Close tab");
                }
                "ctrl-shift-t" => {
                    // 新建标签
                    println!("New tab");
                }
                _ => {}
            }
        });
    }

    /// 切换侧边栏
    pub fn toggle_sidebar(&mut self) {
        self.sidebar_visible = !self.sidebar_visible;
    }

    /// 切换标签
    pub fn switch_tab(&mut self, index: usize) {
        self.active_tab = index;
    }

    /// 添加标签页
    pub fn add_tab(&mut self) {
        self.tab_count += 1;
    }

    /// 关闭标签页
    pub fn close_tab(&mut self, index: usize) {
        if self.tab_count > 1 {
            self.tab_count -= 1;
            if index < self.active_tab {
                self.active_tab -= 1;
            }
        }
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
