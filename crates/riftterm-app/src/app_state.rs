//! 应用状态管理

/// 应用全局状态
#[derive(Debug, Clone)]
pub struct AppContext {
    pub theme: String,
    pub sidebar_visible: bool,
    pub font_size: f32,
}

impl AppContext {
    pub fn new() -> Self {
        Self {
            theme: "riftterm-default".to_string(),
            sidebar_visible: true,
            font_size: 14.0,
        }
    }

    /// 设置主题
    pub fn set_theme(&mut self, theme: String) {
        self.theme = theme;
    }

    /// 切换侧边栏
    pub fn toggle_sidebar(&mut self) {
        self.sidebar_visible = !self.sidebar_visible;
    }
}

impl Default for AppContext {
    fn default() -> Self {
        Self::new()
    }
}
