//! SFTP 客户端

use russh_sftp::client::SftpSession;
use super::file_entry::FileEntry;
use std::sync::{Arc, Mutex as StdMutex};
use std::path::PathBuf;

/// SFTP 客户端
pub struct SFTPClient {
    /// 从 SSH 传入的 SFTP session
    session: Option<Arc<StdMutex<SftpSession>>>,
}

impl SFTPClient {
    pub fn new() -> Self {
        Self { session: None }
    }

    /// 从已有的 SFTP session 创建客户端
    pub fn from_session(session: Arc<StdMutex<SftpSession>>) -> Self {
        Self {
            session: Some(session),
        }
    }

    /// 初始化 SFTP session (从 russh 连接创建)
    pub async fn init(&mut self) -> Result<(), anyhow::Error> {
        if self.session.is_some() {
            Ok(())
        } else {
            anyhow::bail!("No SFTP session available");
        }
    }

    /// 列出目录
    pub async fn list(&self, path: &str) -> Result<Vec<FileEntry>, anyhow::Error> {
        if let Some(ref session) = self.session {
            let guard = session.lock().unwrap();
            let read_dir = guard.read_dir(path).await?;
            let files: Vec<FileEntry> = read_dir.into_iter().map(|entry| {
                let meta = entry.metadata();
                FileEntry {
                    name: entry.file_name(),
                    path: PathBuf::from(path).join(&entry.file_name()),
                    is_dir: meta.is_dir(),
                    size: meta.size.unwrap_or(0),
                    permissions: 0o755,
                    modified: None,
                }
            }).collect();
            Ok(files)
        } else {
            Ok(Vec::new())
        }
    }
}
