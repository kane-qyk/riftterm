//! SSH 客户端

use super::{
    auth::AuthConfig,
    channel::Channel,
    host_key::HostKeyStore,
    reconnect::ReconnectPolicy,
};
use tokio::sync::mpsc;

/// SSH 连接配置
#[derive(Debug, Clone)]
pub struct SSHConnectConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth: AuthConfig,
    pub host_keys: HostKeyStore,
    pub reconnect: ReconnectPolicy,
}

/// SSH 客户端 (异步)
pub struct SSHClient {
    config: SSHConnectConfig,
    channel_tx: mpsc::Sender<Channel>,
    channel_rx: Option<mpsc::Receiver<Channel>>,
}

impl SSHClient {
    pub fn new(config: SSHConnectConfig) -> Self {
        let (tx, rx) = mpsc::channel(64);
        Self {
            config,
            channel_tx: tx,
            channel_rx: Some(rx),
        }
    }

    pub fn config(&self) -> &SSHConnectConfig {
        &self.config
    }

    /// 发起连接
    pub async fn connect(&mut self) -> Result<(), anyhow::Error> {
        // russh 连接将在实际实现中建立
        Ok(())
    }

    /// 断开连接
    pub async fn disconnect(&mut self) -> Result<(), anyhow::Error> {
        Ok(())
    }

    /// 打开 PTY 通道
    pub async fn open_pty(&self, _width: u32, _height: u32) -> Result<Channel, anyhow::Error> {
        Ok(Channel::new())
    }

    /// 发送数据到 SSH 通道
    pub async fn send(&self, data: Vec<u8>) -> Result<(), anyhow::Error> {
        let _ = data;
        Ok(())
    }

    /// 主机密钥验证
    pub fn verify_host_key(&self, host: &str, key: &[u8]) -> bool {
        self.config.host_keys.verify(host, self.config.port, key)
    }
}
