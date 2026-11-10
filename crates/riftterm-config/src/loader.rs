//! 配置加载

use super::model::AppConfig;
use std::path::PathBuf;

/// 配置加载器
pub struct ConfigLoader;

impl ConfigLoader {
    /// 加载配置
    pub fn load() -> Result<AppConfig, anyhow::Error> {
        // 从默认位置加载
        if let Some(dir) = dirs::config_dir() {
            let path = dir.join("riftterm").join("config.toml");
            if path.exists() {
                let content = std::fs::read_to_string(&path)?;
                let config: AppConfig = toml::from_str(&content)?;
                return Ok(config);
            }
        }
        Ok(AppConfig::default())
    }

    /// 获取配置路径
    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("riftterm").join("config.toml"))
    }
}
