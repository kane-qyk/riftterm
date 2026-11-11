//! 会话模型：生命周期、状态机、配置

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use uuid::Uuid;

use super::event::{EventBus, SessionEvent};
pub use riftterm_ssh::SSHClient;
pub use riftterm_ssh::SSHConnectConfig;
pub use riftterm_ssh::AuthConfig;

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

/// 会话信息（含运行时状态）
#[derive(Debug, Clone)]
pub struct SessionInfo {
    /// 配置
    pub config: SessionConfig,
    /// 当前状态
    pub state: SessionState,
    /// 会话 ID
    pub id: SessionId,
    /// SSH 客户端（如果有）
    pub ssh_client: Option<SSHClient>,
}

/// 会话管理器
#[derive(Clone)]
pub struct SessionManager {
    /// 会话 ID → SessionInfo
    sessions: HashMap<Uuid, SessionInfo>,
    /// 活跃会话 ID 顺序（用于标签页排序）
    order: Vec<Uuid>,
    /// 活跃会话索引
    active_index: Option<Uuid>,
    /// 事件总线
    event_bus: Option<EventBus>,
}

impl SessionManager {
    /// 创建新的会话管理器
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
            order: Vec::new(),
            active_index: None,
            event_bus: None,
        }
    }

    /// 用事件总线创建会话管理器
    pub fn with_event_bus(event_bus: EventBus) -> Self {
        Self {
            sessions: HashMap::new(),
            order: Vec::new(),
            active_index: None,
            event_bus: Some(event_bus),
        }
    }

    /// 获取事件总线引用
    pub fn event_bus(&self) -> Option<&EventBus> {
        self.event_bus.as_ref()
    }

    /// 获取事件总线可变引用
    pub fn event_bus_mut(&mut self) -> &mut EventBus {
        self.event_bus.as_mut().expect("EventBus not set")
    }

    /// 创建会话（Idle 状态，不立即连接）
    pub fn create_session(&mut self, config: SessionConfig) -> SessionId {
        let id = SessionId::new();
        let info = SessionInfo {
            config,
            state: SessionState::Idle,
            id,
            ssh_client: None,
        };
        self.sessions.insert(id.0, info);
        self.order.push(id.0);
        if self.active_index.is_none() {
            self.active_index = Some(id.0);
        }
        self.emit(SessionEvent::StateChanged {
            session_id: id,
            state: SessionState::Idle,
        });
        id
    }

    /// 启动会话（进入 Connecting → Connected）
    pub async fn connect_session(&mut self, session_id: SessionId) -> Result<(), anyhow::Error> {
        let session_id = session_id;
        let info = self.sessions.get_mut(&session_id.0).ok_or_else(|| {
            anyhow::anyhow!("Session {} not found", session_id)
        })?;
        info.state = SessionState::Connecting;

        // 根据协议类型执行不同的连接逻辑
        let protocol = info.config.protocol.clone();
        let connected = match protocol {
            SessionProtocol::Ssh { host, port, username } => {
                let mut client = SSHClient::new(SSHConnectConfig {
                    host,
                    port,
                    username,
                    auth: AuthConfig::default(),
                    host_keys: Default::default(),
                    reconnect: Default::default(),
                });
                client.connect().await?;
                info.ssh_client = Some(client);
                true
            }
            SessionProtocol::Local { .. } => {
                // 本地 shell 直接标记为已连接
                true
            }
        };

        if connected {
            info.state = SessionState::Connected;
        }
        let state = info.state.clone();
        self.emit(SessionEvent::StateChanged {
            session_id,
            state,
        });
        self.emit(SessionEvent::Connected { session_id });
        Ok(())
    }

    /// 断开会话连接
    pub async fn disconnect_session(&mut self, session_id: SessionId) -> Result<(), anyhow::Error> {
        let session_id = session_id;
        {
            let info = self.sessions.get_mut(&session_id.0).ok_or_else(|| {
                anyhow::anyhow!("Session {} not found", session_id)
            })?;
            info.state = SessionState::Closing;
        }
        self.emit(SessionEvent::StateChanged {
            session_id,
            state: SessionState::Closing,
        });

        {
            let info = self.sessions.get_mut(&session_id.0).unwrap();
            if let Some(ref mut client) = info.ssh_client {
                client.disconnect().await?;
            }
            info.state = SessionState::Closed;
        }
        self.emit(SessionEvent::Disconnected {
            session_id,
            reason: None,
        });
        Ok(())
    }

    /// 重新连接会话
    pub async fn reconnect_session(&mut self, session_id: SessionId) -> Result<(), anyhow::Error> {
        let session_id = session_id;
        {
            let info = self.sessions.get_mut(&session_id.0).ok_or_else(|| {
                anyhow::anyhow!("Session {} not found", session_id)
            })?;
            info.state = SessionState::Reconnecting;
        }
        self.emit(SessionEvent::StateChanged {
            session_id,
            state: SessionState::Reconnecting,
        });

        if let Some(ref mut client) = self.sessions.get_mut(&session_id.0).unwrap().ssh_client {
            client.disconnect().await.ok();
            client.connect().await?;
        }

        if let Some(info) = self.sessions.get_mut(&session_id.0) {
            info.state = SessionState::Connected;
        }
        self.emit(SessionEvent::Connected { session_id });
        Ok(())
    }

    /// 关闭会话（保留配置，状态回 Idle）
    pub fn close_session(&mut self, session_id: SessionId) {
        let session_id = session_id;
        if let Some(info) = self.sessions.get_mut(&session_id.0) {
            info.state = SessionState::Closing;
        }
        self.emit(SessionEvent::StateChanged {
            session_id,
            state: SessionState::Closing,
        });

        if let Some(info) = self.sessions.get_mut(&session_id.0) {
            info.state = SessionState::Closed;
        }
        self.emit(SessionEvent::Disconnected {
            session_id,
            reason: Some("closed".to_string()),
        });
    }

    /// 删除会话（移除配置）
    pub fn delete_session(&mut self, session_id: SessionId) {
        if let Some(info) = self.sessions.remove(&session_id.0) {
            self.order.retain(|&id| id != session_id.0);
            if self.active_index == Some(session_id.0) {
                self.active_index = self.order.first().copied();
            }
            let _ = info;
        }
    }

    /// 切换活跃会话
    pub fn set_active(&mut self, session_id: SessionId) {
        self.active_index = Some(session_id.0);
    }

    /// 获取活跃会话 ID
    pub fn active_session_id(&self) -> Option<SessionId> {
        self.active_index.map(SessionId)
    }

    /// 获取会话列表（按顺序）
    pub fn session_ids_ordered(&self) -> Vec<SessionId> {
        self.order.iter().map(|&id| SessionId(id)).collect()
    }

    /// 获取会话
    pub fn session(&self, id: SessionId) -> Option<&SessionInfo> {
        self.sessions.get(&id.0)
    }

    /// 获取活跃会话
    pub fn active_session(&self) -> Option<&SessionInfo> {
        self.active_index.and_then(|id| self.sessions.get(&id))
    }

    /// 发射事件
    fn emit(&self, event: SessionEvent) {
        if let Some(ref bus) = self.event_bus {
            let _ = bus.send_session(event);
        }
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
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
