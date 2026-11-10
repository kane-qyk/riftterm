//! 工作区模型

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

/// 工作区标识
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkspaceId(pub Uuid);

impl WorkspaceId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

/// 工作区
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub id: WorkspaceId,
    /// 工作区名称
    pub name: String,
    /// 工作区文件路径
    pub path: PathBuf,
    /// 会话列表
    pub session_ids: Vec<super::SessionId>,
    /// 当前活跃会话
    pub active_session: Option<super::SessionId>,
    /// 标签页顺序
    pub tab_order: Vec<super::SessionId>,
}

impl Workspace {
    pub fn new(name: &str, path: PathBuf) -> Self {
        Self {
            id: WorkspaceId::new(),
            name: name.to_string(),
            path,
            session_ids: Vec::new(),
            active_session: None,
            tab_order: Vec::new(),
        }
    }

    /// 添加会话
    pub fn add_session(&mut self, session_id: super::SessionId) {
        if !self.session_ids.contains(&session_id) {
            self.session_ids.push(session_id);
        }
        if !self.tab_order.contains(&session_id) {
            self.tab_order.push(session_id);
        }
        self.active_session = Some(session_id);
    }

    /// 移除会话
    pub fn remove_session(&mut self, session_id: super::SessionId) {
        self.session_ids.retain(|&id| id != session_id);
        self.tab_order.retain(|&id| id != session_id);
        if self.active_session == Some(session_id) {
            self.active_session = self.tab_order.first().copied();
        }
    }

    /// 获取所有会话 (按标签顺序)
    pub fn sessions(&self) -> &[super::SessionId] {
        &self.tab_order
    }
}
