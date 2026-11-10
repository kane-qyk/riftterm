//! SFTP 客户端

use russh_sftp::client::SftpSession;
use super::file_entry::FileEntry;

/// SFTP 客户端
pub struct SFTPClient {
    session: Option<SftpSession>,
}

impl SFTPClient {
    pub fn new() -> Self {
        Self { session: None }
    }

    /// 初始化 SFTP session
    pub async fn init(&mut self) -> Result<(), anyhow::Error> {
        Ok(())
    }

    /// 列出目录
    pub async fn list(&self, path: &str) -> Result<Vec<FileEntry>, anyhow::Error> {
        let _ = path;
        Ok(Vec::new())
    }
}
