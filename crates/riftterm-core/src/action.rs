//! 动作系统：用户操作的抽象

use serde::{Deserialize, Serialize};

/// 用户动作
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    /// SSH 连接
    SshConnect { session_id: super::SessionId },
    /// SSH 断开
    SshDisconnect { session_id: super::SessionId },
    /// 重新连接
    Reconnect { session_id: super::SessionId },
    /// 新建会话
    SessionNew,
    /// 关闭会话
    SessionClose { session_id: super::SessionId },
    /// 删除会话
    SessionDelete { session_id: super::SessionId },
    /// 编辑会话
    SessionEdit { session_id: super::SessionId },
    /// 切换标签
    TabChange { tab_index: usize },
    /// 新建标签
    TabNew,
    /// 关闭标签
    TabClose { tab_index: usize },
    /// 复制
    Copy,
    /// 粘贴
    Paste,
    /// 全选
    SelectAll,
    /// 清屏
    ClearScreen,
    /// 重置终端
    ResetTerminal,
    /// 调整终端尺寸
    ResizeTerminal { rows: u16, cols: u16 },
    /// 切换侧边栏
    ToggleSidebar,
    /// 打开设置
    OpenSettings,
    /// 主题变更
    ThemeChanged { theme: String },
    /// 命令面板
    ShowCommandPalette,
}

/// 动作处理器 trait
pub trait ActionHandler: Send + 'static {
    /// 处理动作
    fn handle(&self, action: &Action);

    /// 是否可以执行该动作 (用于快捷键状态)
    fn can_handle(&self, action: &Action) -> bool {
        let _ = action;
        true
    }
}

/// 无操作的动作处理器 (默认实现)
pub struct NoopActionHandler;

impl ActionHandler for NoopActionHandler {
    fn handle(&self, _action: &Action) {}
    fn can_handle(&self, _action: &Action) -> bool {
        true
    }
}
