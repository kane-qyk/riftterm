//! riftterm-core: 核心领域模型
//!
//! 包含会话管理、工作区、事件总线、动作系统等不依赖 GPUI 的核心逻辑。

pub mod session;
pub mod event;
pub mod action;
pub mod workspace;
pub mod config;

pub use session::{SessionId, SessionState, SessionConfig, SessionManager, SessionInfo};
pub use event::{EventBus, Event};
pub use action::{Action, ActionHandler};
pub use workspace::{Workspace, WorkspaceId};
pub use config::ConfigStore;
