//! SFTP 传输操作

use serde::{Deserialize, Serialize};

/// 传输操作
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferOperation {
    Upload,
    Download,
}

/// 传输状态
#[derive(Debug, Clone, PartialEq)]
pub enum TransferStatus {
    Pending,
    Transferring(f64),
    Complete,
    Error(String),
}
