//! 重连策略

use serde::{Deserialize, Serialize};

/// 重连策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReconnectPolicy {
    /// 是否启用
    pub enabled: bool,
    /// 最大重试次数
    pub max_retries: u32,
    /// 重试间隔 (毫秒)
    pub interval_ms: u64,
}

impl Default for ReconnectPolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            max_retries: 5,
            interval_ms: 1000,
        }
    }
}
