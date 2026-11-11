//! SSH 认证配置

use serde::{Deserialize, Serialize};

/// 认证配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub method: super::auth::AuthMethod,
    /// 密码 (可选, 推荐存储在系统 Keyring 中)
    pub password: Option<String>,
    /// 私钥路径
    pub private_key_path: Option<String>,
    /// Agent 使用
    pub use_agent: bool,
}

/// 认证结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthResult {
    Success,
    Failure(String),
    Partial,
}

/// SSH 认证方法
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthMethod {
    None,
    Password,
    PublicKey,
    Agent,
    PublicKeyOrPassword,
}

impl Default for AuthMethod {
    fn default() -> Self {
        Self::None
    }
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            method: AuthMethod::PublicKeyOrPassword,
            password: None,
            private_key_path: None,
            use_agent: false,
        }
    }
}
