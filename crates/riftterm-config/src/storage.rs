//! 配置存储

use super::model::AppConfig;
use std::path::PathBuf;

/// 配置存储
pub struct ConfigStorage {
    path: PathBuf,
}

impl ConfigStorage {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    /// 保存配置
    pub fn save(&self, config: &AppConfig) -> Result<(), anyhow::Error> {
        let content = toml::to_string_pretty(config)?;
        std::fs::write(&self.path, content)?;
        Ok(())
    }

    /// 加载配置
    pub fn load(&self) -> Result<AppConfig, anyhow::Error> {
        let content = std::fs::read_to_string(&self.path)?;
        let config: AppConfig = toml::from_str(&content)?;
        Ok(config)
    }
}
