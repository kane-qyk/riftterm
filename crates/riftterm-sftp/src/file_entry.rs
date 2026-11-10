//! SFTP 文件条目

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// SFTP 文件条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<String>,
    pub permissions: u32,
}
