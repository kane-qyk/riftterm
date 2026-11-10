//! 应用启动与生命周期

/// 应用启动
pub fn run_app() {
    let app = gpui::Application::new();
    let _ = app;
}

/// 应用状态
pub struct AppState {
    pub theme: String,
    pub sidebar_visible: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            theme: "riftterm-default".to_string(),
            sidebar_visible: true,
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
