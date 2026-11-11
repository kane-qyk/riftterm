//! 主机密钥管理

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// 主机密钥存储
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostKeyStore {
    /// host:port -> key (base64)
    keys: HashMap<String, String>,
    /// 自动接受未知主机
    pub auto_accept: bool,
}

impl HostKeyStore {
    pub fn new() -> Self {
        Self {
            keys: HashMap::new(),
            auto_accept: false,
        }
    }

    /// 获取主机密钥标识 (host:port 格式)
    pub fn host_key_id(&self) -> String {
        format!("{}:{}", "localhost", 22)
    }

    /// 获取指定 host:port 的主机密钥标识
    pub fn host_key_id_at(&self, host: &str, port: u16) -> String {
        format!("{host}:{port}")
    }

    /// 验证主机密钥
    pub fn verify(&self, host: &str, port: u16, key: &[u8]) -> bool {
        let key_str = base64_key(key);
        let host_port = format!("{host}:{port}");
        if let Some(stored) = self.keys.get(&host_port) {
            stored == &key_str
        } else {
            self.auto_accept
        }
    }

    /// 存储主机密钥
    pub fn store(&mut self, host: &str, port: u16, key: &[u8]) {
        let key_str = base64_key(key);
        self.keys.insert(format!("{host}:{port}"), key_str);
    }

    /// 移除主机密钥
    pub fn remove(&mut self, host: &str, port: u16) {
        self.keys.remove(&format!("{host}:{port}"));
    }

    /// 获取存储的数量
    pub fn len(&self) -> usize {
        self.keys.len()
    }
}

impl Default for HostKeyStore {
    fn default() -> Self {
        Self::new()
    }
}

fn base64_key(key: &[u8]) -> String {
    // 简单的 base64 编码
    key.iter().map(|b| format!("{b:02X}")).collect()
}
