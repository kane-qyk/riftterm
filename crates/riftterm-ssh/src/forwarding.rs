//! 端口转发

use serde::{Deserialize, Serialize};

/// 端口转发配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForwardConfig {
    pub local_port: u16,
    pub remote_host: String,
    pub remote_port: u16,
}

/// 端口转发类型
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortForward {
    /// 本地端口转发
    Local {
        bound_address: String,
        bound_port: u16,
        remote_host: String,
        remote_port: u16,
    },
    /// 远程端口转发
    Remote {
        bound_address: String,
        bound_port: u16,
        remote_host: String,
        remote_port: u16,
    },
}
