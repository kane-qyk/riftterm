//! 事件总线：会话与 UI 之间的解耦通信

use std::fmt;
use tokio::sync::broadcast;

/// 会话事件
#[derive(Debug, Clone)]
pub enum SessionEvent {
    /// 状态变更
    StateChanged {
        session_id: crate::SessionId,
        state: super::SessionState,
    },
    /// 收到终端输出
    Output {
        session_id: crate::SessionId,
        data: Vec<u8>,
    },
    /// 连接建立
    Connected { session_id: crate::SessionId },
    /// 连接断开
    Disconnected {
        session_id: crate::SessionId,
        reason: Option<String>,
    },
    /// 连接失败
    ConnectionFailed {
        session_id: crate::SessionId,
        error: String,
    },
    /// 终端尺寸变更
    Resized {
        session_id: crate::SessionId,
        rows: u16,
        cols: u16,
    },
}

impl fmt::Display for SessionEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionEvent::StateChanged { session_id, state } => {
                write!(f, "Session {session_id} state: {state}")
            }
            SessionEvent::Output { session_id, data } => {
                write!(f, "Session {session_id} output: {} bytes", data.len())
            }
            SessionEvent::Connected { session_id } => {
                write!(f, "Session {session_id} connected")
            }
            SessionEvent::Disconnected { session_id, reason } => {
                write!(
                    f,
                    "Session {session_id} disconnected{}",
                    reason
                        .as_ref()
                        .map(|r| format!(": {r}"))
                        .unwrap_or_default()
                )
            }
            SessionEvent::ConnectionFailed { session_id, error } => {
                write!(f, "Session {session_id} connection failed: {error}")
            }
            SessionEvent::Resized {
                session_id,
                rows,
                cols,
            } => write!(f, "Session {session_id} resized: {cols}x{rows}"),
        }
    }
}

/// 通用事件类型 (包含所有事件)
#[derive(Debug, Clone)]
pub enum Event {
    Session(SessionEvent),
    /// UI 相关事件
    Ui(UiEvent),
}

/// UI 事件
#[derive(Debug, Clone)]
pub enum UiEvent {
    /// 新建会话
    SessionNew,
    /// 会话列表变更
    SessionListChanged,
    /// 主题变更
    ThemeChanged(String),
    /// 配置变更
    ConfigChanged,
    /// 侧边栏可见性
    SidebarToggled(bool),
}

/// 事件总线 (newtype wrapper)
#[derive(Clone)]
pub struct EventBus {
    inner: broadcast::Sender<Event>,
}

impl EventBus {
    /// 创建新的事件总线
    pub fn new() -> (Self, broadcast::Receiver<Event>) {
        let (tx, rx) = broadcast::channel(64);
        (Self { inner: tx }, rx)
    }

    /// 发送会话事件
    pub fn send_session(&self, event: SessionEvent) -> Result<usize, broadcast::error::SendError<Event>> {
        self.inner.send(Event::Session(event))
    }
}

impl Default for EventBus {
    fn default() -> Self {
        let (tx, _rx) = broadcast::channel(64);
        Self { inner: tx }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_bus_create() {
        let (bus, _rx) = EventBus::new();
        // channel(64) creates a Sender with a receiver inside, so count is >= 1
        assert!(bus.inner.receiver_count() >= 1);
    }

    #[test]
    fn test_session_event_display() {
        let event = SessionEvent::Connected {
            session_id: crate::SessionId::new(),
        };
        assert!(format!("{}", event).starts_with("Session "));
    }
}
