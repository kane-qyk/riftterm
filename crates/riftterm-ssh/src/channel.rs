//! SSH 通道

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 通道标识
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChannelId(pub Uuid);

impl ChannelId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

/// SSH 通道
#[derive(Debug, Clone)]
pub struct Channel {
    pub id: ChannelId,
    pub channel_type: ChannelType,
}

impl Channel {
    pub fn new() -> Self {
        Self {
            id: ChannelId::new(),
            channel_type: ChannelType::Session,
        }
    }
}

/// 通道类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelType {
    Session,
    X11,
    DirectTCPIP,
    ForwardedTCPIP,
    Pty { width: u32, height: u32 },
}
