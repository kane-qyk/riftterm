//! 会话模型：生命周期、状态机、配置

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// 会话唯一标识
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub Uuid);

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl SessionId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

/// SSH 会话状态机
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionState {
    /// 空闲，等待连接
    Idle,
    /// 正在建立连接
    Connecting,
    /// 正在认证
    Authenticating,
    /// 已连接，可用
    Connected,
    /// 重连中
    Reconnecting,
    /// 连接失败，含错误信息
    Failed(String),
    /// 正在关闭
    Closing,
    /// 已关闭
    Closed,
}

impl Default for SessionState {
    fn default() -> Self {
        Self::Idle
    }
}

impl fmt::Display for SessionState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionState::Idle => write!(f, "Idle"),
            SessionState::Connecting => write!(f, "Connecting"),
            SessionState::Authenticating => write!(f, "Authenticating"),
            SessionState::Connected => write!(f, "Connected"),
            SessionState::Reconnecting => write!(f, "Reconnecting"),
            SessionState::Failed(msg) => write!(f, "Failed: {msg}"),
            SessionState::Closing => write!(f, "Closing"),
            SessionState::Closed => write!(f, "Closed"),
        }
    }
}

/// 会话协议类型
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionProtocol {
    /// SSH 连接
    Ssh {
        host: String,
        port: u16,
        username: String,
    },
    /// 本地 Shell
    Local {
        /// 可执行文件路径 (e.g. "powershell.exe", "bash")
        command: String,
        /// 工作目录
        cwd: Option<String>,
    },
}

/// 会话配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    /// 会话名称
    pub name: String,
    /// 协议类型
    pub protocol: SessionProtocol,
    /// 认证方式 (SSH)
    pub auth_method: AuthMethod,
    /// 终端类型
    pub term: String,
    /// 字体大小
    pub font_size: f32,
    /// 主题名
    pub theme: String,
    /// 主机密钥是否验证
    pub verify_host_key: bool,
}

impl SessionConfig {
    pub fn local(name: &str) -> Self {
        Self {
            name: name.to_string(),
            protocol: SessionProtocol::Local {
                command: "cmd".to_string(),
                cwd: None,
            },
            auth_method: AuthMethod::None,
            term: "xterm-256color".to_string(),
            font_size: 14.0,
            theme: "riftterm-default".to_string(),
            verify_host_key: true,
        }
    }

    pub fn ssh(host: &str, port: u16, username: &str) -> Self {
        Self {
            name: format!("{username}@{host}"),
            protocol: SessionProtocol::Ssh {
                host: host.to_string(),
                port,
                username: username.to_string(),
            },
            auth_method: AuthMethod::PublicKey,
            term: "xterm-256color".to_string(),
            font_size: 14.0,
            theme: "riftterm-default".to_string(),
            verify_host_key: true,
        }
    }
}

/// SSH 认证方式
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthMethod {
    /// 无认证 (本地 shell)
    None,
    /// 密码认证
    Password,
    /// 公钥认证
    PublicKey,
    /// SSH Agent
    Agent,
    /// 公钥 + 密码
    PublicKeyOrPassword,
}

impl Default for AuthMethod {
    fn default() -> Self {
        Self::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_id_new() {
        let id1 = SessionId::new();
        let id2 = SessionId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_session_state_display() {
        assert_eq!(format!("{}", SessionState::Idle), "Idle");
        assert_eq!(format!("{}", SessionState::Connected), "Connected");
        assert_eq!(
            format!("{}", SessionState::Failed("timeout".to_string())),
            "Failed: timeout"
        );
    }

    #[test]
    fn test_session_config_local() {
        let config = SessionConfig::local("Local Shell");
        assert!(matches!(config.protocol, SessionProtocol::Local { .. }));
        assert_eq!(config.name, "Local Shell");
        assert_eq!(config.auth_method, AuthMethod::None);
    }

    #[test]
    fn test_session_config_ssh() {
        let config = SessionConfig::ssh("192.168.1.1", 22, "root");
        assert!(matches!(config.protocol, SessionProtocol::Ssh { .. }));
        assert_eq!(config.auth_method, AuthMethod::PublicKey);
        assert!(config.verify_host_key);
    }
}
