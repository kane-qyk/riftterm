//! 配置模型

use serde::{Deserialize, Serialize};

/// 连接配置（Connection Profile）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionProfile {
    /// 配置名称
    pub name: String,
    /// 主机地址
    pub host: String,
    /// 端口
    pub port: u16,
    /// 用户名
    pub username: String,
    /// 认证方法
    #[serde(default)]
    pub auth_method: String,
    /// 是否最近使用
    #[serde(default)]
    pub is_recent: bool,
}

/// 应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// 字体
    pub font: FontConfig,
    /// 主题
    pub theme: String,
    /// 外观
    pub appearance: AppearanceConfig,
    /// 窗口
    pub window: WindowConfig,
    /// 侧边栏可见
    #[serde(default = "default_sidebar_visible")]
    pub sidebar_visible: bool,
    /// 自动重连
    #[serde(default)]
    pub auto_reconnect: bool,
    /// 最近打开的会话
    #[serde(default)]
    pub recent_sessions: Vec<String>,
    /// 连接配置列表
    #[serde(default)]
    pub connection_profiles: Vec<ConnectionProfile>,
}

fn default_sidebar_visible() -> bool { true }

/// 字体配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontConfig {
    pub name: String,
    pub size: f32,
}

/// 外观配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceConfig {
    pub opacity: f32,
    pub cursor_style: CursorStyle,
}

/// 光标样式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CursorStyle {
    Block,
    Underline,
    Line,
}

/// 窗口配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowConfig {
    pub width: f64,
    pub height: f64,
    pub maximized: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            font: FontConfig {
                name: "JetBrains Mono".to_string(),
                size: 14.0,
            },
            theme: "riftterm-default".to_string(),
            appearance: AppearanceConfig {
                opacity: 1.0,
                cursor_style: CursorStyle::Block,
            },
            window: WindowConfig {
                width: 1024.0,
                height: 768.0,
                maximized: false,
            },
            sidebar_visible: default_sidebar_visible(),
            auto_reconnect: true,
            recent_sessions: Vec::new(),
            connection_profiles: Vec::new(),
        }
    }
}
