//! 应用启动与生命周期

/// 应用启动
pub fn run_app() {
    // GPUI App 初始化将在后续实现
    // 当前使用最低依赖，确保编译通过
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
