//! 应用启动与生命周期

use gpui::{Application, AppContext, Global, WindowOptions};
use riftterm_core::SessionManager;
use riftterm_ui::AppShell;

/// 应用状态 (GPUI 全局)
#[derive(Clone)]
pub struct AppState {
    pub session_manager: SessionManager,
    pub theme: String,
    pub sidebar_visible: bool,
}

impl Global for AppState {}

/// 应用启动入口
pub fn run_app() {
    let app = Application::new();

    app.run(move |cx| {
        // 创建应用状态
        let mut state = AppState {
            session_manager: SessionManager::new(),
            theme: "riftterm-default".to_string(),
            sidebar_visible: true,
        };

        // 注册全局状态
        cx.set_global(state.clone());

        // 创建主窗口
        let window = cx.open_window(WindowOptions::default(), |_window, _app| {
            // 先构造 shell，再封装为 Entity
            let shell = {
                let s = AppShell::new(_window, _app);
                s
            };
            // 使用 _app.new 创建 Entity<AppShell>
            _app.new::<AppShell>(|_cx| shell)
        }).unwrap();
        let _ = window;

        let sm = cx.global::<AppState>().session_manager.session_ids_ordered();
        println!("RiftTerm started with {} sessions", sm.len());
    });
}

impl AppState {
    pub fn new() -> Self {
        Self {
            session_manager: SessionManager::new(),
            theme: "riftterm-default".to_string(),
            sidebar_visible: true,
        }
    }

    /// 创建新的应用状态（用于克隆到 GPUI 上下文）
    pub fn new_global() -> Self {
        Self::new()
    }

    /// 克隆为 GPUI 全局状态
    pub fn clone_global(&self) -> Self {
        self.clone()
    }

    /// 添加一个 SSH 会话
    pub fn add_ssh_session(&mut self, host: &str, port: u16, username: &str) {
        let config = riftterm_core::SessionConfig::ssh(host, port, username);
        let name = config.name.clone();
        let session_id = self.session_manager.create_session(config);
        println!("Created SSH session: {} ({})", name, session_id);
    }

    /// 添加一个本地 Shell 会话
    pub fn add_local_session(&mut self, name: &str) {
        let config = riftterm_core::SessionConfig::local(name);
        let session_name = config.name.clone();
        let session_id = self.session_manager.create_session(config);
        println!("Created local session: {} ({})", session_name, session_id);
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
