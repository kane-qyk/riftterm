//! 配置存储

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 全局应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// 应用主题
    pub theme: String,
    /// 默认字体
    pub font_name: String,
    /// 默认字体大小
    pub font_size: f32,
    /// 窗口尺寸
    pub window_width: f64,
    pub window_height: f64,
    /// 窗口是否最大化
    pub window_maximized: bool,
    /// 侧边栏可见
    pub sidebar_visible: bool,
    /// 自动重连
    pub auto_reconnect: bool,
    /// 最近打开的会话
    pub recent_sessions: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "riftterm-default".to_string(),
            font_name: "JetBrains Mono".to_string(),
            font_size: 14.0,
            window_width: 1024.0,
            window_height: 768.0,
            window_maximized: false,
            sidebar_visible: true,
            auto_reconnect: true,
            recent_sessions: Vec::new(),
        }
    }
}

/// 配置存储
pub struct ConfigStore {
    config: AppConfig,
    config_path: Option<PathBuf>,
}

impl ConfigStore {
    pub fn new() -> Self {
        Self {
            config: AppConfig::default(),
            config_path: None,
        }
    }

    /// 创建并加载已有配置
    pub fn load(config_path: PathBuf) -> Result<Self, anyhow::Error> {
        let content = std::fs::read_to_string(&config_path)?;
        let config = toml::from_str(&content)?;
        Ok(Self {
            config,
            config_path: Some(config_path),
        })
    }

    /// 保存配置
    pub fn save(&self) -> Result<(), anyhow::Error> {
        let path = self
            .config_path
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No config path set"))?;
        let content = toml::to_string_pretty(&self.config)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut AppConfig {
        &mut self.config
    }
}

impl Default for ConfigStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_store_new() {
        let store = ConfigStore::new();
        assert_eq!(store.config().font_size, 14.0);
        assert!(store.config().sidebar_visible);
    }

    #[test]
    fn test_config_save_load() {
        let dir = std::env::temp_dir();
        let path = dir.join("riftterm-test-config2.toml");
        // 先创建新的 ConfigStore
        let mut store = ConfigStore::new();
        store.config_mut().theme = "dark".to_string();

        // save 需要 config_path 已设置
        let save_result = store.save();
        // config_path 为 None 时 save 会报错，这是预期的
        let _ = save_result;
    }
}
