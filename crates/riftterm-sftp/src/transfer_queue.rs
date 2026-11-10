//! SFTP 传输队列

use super::transfer::{TransferOperation, TransferStatus};

/// 传输条目
#[derive(Debug, Clone)]
pub struct TransferItem {
    pub local_path: String,
    pub remote_path: String,
    pub operation: TransferOperation,
    pub status: TransferStatus,
}

/// 传输队列
pub struct TransferQueue {
    items: Vec<TransferItem>,
}

impl TransferQueue {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
        }
    }

    pub fn add(&mut self, item: TransferItem) {
        self.items.push(item);
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl Default for TransferQueue {
    fn default() -> Self {
        Self::new()
    }
}
