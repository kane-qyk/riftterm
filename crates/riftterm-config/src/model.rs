//! 配置模型

use serde::{Deserialize, Serialize};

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
}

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
        }
    }
}
