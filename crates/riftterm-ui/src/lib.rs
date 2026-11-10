//! riftterm-ui: GPUI 视图和组件
//!
//! 包含主窗口、侧边栏、标签页、终端视图等。

pub mod shell;
pub mod sidebar;
pub mod tabs;
pub mod terminal;
pub mod sftp;
pub mod settings;
pub mod components;

pub use shell::AppShell;
pub use sidebar::Sidebar;
pub use tabs::TabBar;
pub use terminal::TerminalView;
pub use sftp::SFTPView;
pub use settings::SettingsView;
