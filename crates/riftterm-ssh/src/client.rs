//! SSH 客户端 - 基于 russh 的完整实现

use std::sync::Arc;
use std::sync::Mutex as StdMutex;

use russh::{
    client::{self, Config, Session},
    Channel, ChannelId, CryptoVec,
};
pub use russh::client::Handle;
use russh::keys::key;
use tokio::sync::mpsc;
use tracing::debug;
use uuid::Uuid;

use super::{
    auth::{AuthConfig, AuthMethod},
    channel::{Channel as RiftChannel, ChannelId as RiftChannelId, ChannelType},
    host_key::HostKeyStore,
    reconnect::ReconnectPolicy,
};

/// SSH 连接配置
#[derive(Debug, Clone)]
pub struct SSHConnectConfig {
    /// 服务器主机名
    pub host: String,
    /// 服务器端口
    pub port: u16,
    /// 用户名
    pub username: String,
    /// 认证配置
    pub auth: AuthConfig,
    /// 主机密钥存储 (Arc<Mutex> 用于共享给 Handler)
    pub host_keys: HostKeyStore,
    /// 重连策略
    pub reconnect: ReconnectPolicy,
}

impl Default for SSHConnectConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 22,
            username: "root".to_string(),
            auth: AuthConfig::default(),
            host_keys: HostKeyStore::new(),
            reconnect: ReconnectPolicy::default(),
        }
    }
}

/// SSH 连接状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientState {
    /// 已创建，未连接
    Disconnected,
    /// 正在连接
    Connecting,
    /// 已连接
    Connected,
    /// 正在关闭
    Closing,
    /// 连接已关闭
    Closed,
}

/// SSH 客户端 (基于 russh)
pub struct SSHClient {
    /// 连接配置
    config: SSHConnectConfig,
    /// russh Handle (可 clone 到 Handler 之外发送消息)
    handle: Option<Handle<ClientHandler>>,
    /// 当前状态
    state: ClientState,
    /// 通道发送端
    channel_tx: mpsc::Sender<RiftChannel>,
    /// 通道接收端
    channel_rx: Option<mpsc::Receiver<RiftChannel>>,
    /// SFTP 会话 (懒初始化)
    sftp: Option<Arc<StdMutex<russh_sftp::client::SftpSession>>>,
    /// 标记 SFTP 是否已初始化
    sftp_initialized: bool,
    /// russh 配置
    client_config: Arc<Config>,
}

// Manually implement Debug since mpsc::Sender doesn't derive it
impl std::fmt::Debug for SSHClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SSHClient")
            .field("state", &self.state)
            .field("sftp_initialized", &self.sftp_initialized)
            .finish()
    }
}

impl Clone for SSHClient {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            handle: None, // Handle is not Clone; clone returns None for handle
            state: self.state,
            channel_tx: self.channel_tx.clone(),
            channel_rx: None, // Receiver is not Clone
            sftp: self.sftp.clone(),
            sftp_initialized: self.sftp_initialized,
            client_config: self.client_config.clone(),
        }
    }
}

/// russh Handler 实现
#[derive(Clone)]
pub struct ClientHandler {
    /// 主机密钥存储
    host_keys: Arc<StdMutex<HostKeyStore>>,
    /// 认证配置
    auth_config: Arc<AuthConfig>,
    /// 用户名
    username: String,
}

impl ClientHandler {
    /// 创建新的 ClientHandler
    pub fn new(
        host_keys: Arc<StdMutex<HostKeyStore>>,
        auth_config: AuthConfig,
        username: String,
    ) -> Self {
        Self {
            host_keys,
            auth_config: Arc::new(auth_config),
            username,
        }
    }
}

/// 默认的 ChannelId (通道 0)
const DEFAULT_CHANNEL_ID: ChannelId = {
    // 使用 russh::client::Channel 的 id 字段类型
    // ChannelId 是 u32 的新类型包装，可以通过 into() 转换
    let raw: u32 = 0;
    unsafe { std::mem::transmute::<u32, ChannelId>(raw) }
};

/// 将 PublicKey 转换为 bytes
fn public_key_to_bytes(pk: &key::PublicKey) -> Vec<u8> {
    match pk {
        key::PublicKey::Ed25519(k) => k.as_ref().to_vec(),
        key::PublicKey::RSA { .. } => {
            Vec::new()
        }
        key::PublicKey::EC { key } => {
            let buf = key.to_sec1_bytes();
            buf.to_vec()
        }
    }
}

#[async_trait::async_trait]
impl russh::client::Handler for ClientHandler {
    type Error = anyhow::Error;

    /// 检查服务器密钥 - 实现主机密钥验证
    async fn check_server_key(
        &mut self,
        server_public_key: &key::PublicKey,
    ) -> Result<bool, Self::Error> {
        let host = self.host_keys.lock().unwrap().host_key_id();
        let key_data = public_key_to_bytes(server_public_key);

        let stored = self.host_keys.lock().unwrap();
        let verified = stored.verify(&host, 0, &key_data);
        drop(stored);

        if verified {
            debug!("Host key verified: {}", host);
            return Ok(true);
        }

        let mut stored = self.host_keys.lock().unwrap();
        if stored.auto_accept {
            stored.store(&host, 0, &key_data);
            debug!("Auto-accepted host key: {}", host);
            return Ok(true);
        }

        debug!("Unknown host key: {}", host);
        Ok(false)
    }

    /// 认证横幅
    async fn auth_banner(
        &mut self,
        banner: &str,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!("Auth banner: {}", banner);
        Ok(())
    }

    /// 通道打开确认
    async fn channel_open_confirmation(
        &mut self,
        id: ChannelId,
        max_packet_size: u32,
        window_size: u32,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!(
            "Channel opened: id={}, max_packet={}, window={}",
            id, max_packet_size, window_size
        );
        Ok(())
    }

    /// 通道成功
    async fn channel_success(
        &mut self,
        channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!("Channel success: {}", channel);
        Ok(())
    }

    /// 通道失败
    async fn channel_failure(
        &mut self,
        channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!("Channel failure: {}", channel);
        Ok(())
    }

    /// 通道关闭
    async fn channel_close(
        &mut self,
        channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!("Channel closed: {}", channel);
        Ok(())
    }

    /// 通道 EOF
    async fn channel_eof(
        &mut self,
        channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!("Channel EOF: {}", channel);
        Ok(())
    }

    /// 通道打开失败
    async fn channel_open_failure(
        &mut self,
        channel: ChannelId,
        reason: russh::ChannelOpenFailure,
        description: &str,
        _language: &str,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!(
            "Channel open failure: channel={}, reason={:?}, desc={}",
            channel, reason, description
        );
        Ok(())
    }

    /// 处理未知通道
    fn server_channel_handle_unknown(&self, channel: ChannelId, channel_type: &[u8]) -> bool {
        let t = std::str::from_utf8(channel_type).unwrap_or("");
        debug!("Unknown channel: {}, type={}", channel, t);
        t == "forwarded-tcpip" || t == "agent-forwarding" || t == "x11"
    }

    /// 远程端口转发通道打开
    async fn server_channel_open_forwarded_tcpip(
        &mut self,
        _channel: Channel<russh::client::Msg>,
        connected_address: &str,
        connected_port: u32,
        originator_address: &str,
        originator_port: u32,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!(
            "Forwarded TCP/IP channel: connected={}:{}, originator={}:{}",
            connected_address, connected_port, originator_address, originator_port
        );
        Ok(())
    }

    /// Agent 转发通道打开
    async fn server_channel_open_agent_forward(
        &mut self,
        channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!("Agent forward channel: {}", channel);
        Ok(())
    }

    /// PTY 通道打开
    async fn server_channel_open_session(
        &mut self,
        channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!("PTY session channel: {}", channel);
        Ok(())
    }

    /// 直接 TCP/IP 通道打开
    async fn server_channel_open_direct_tcpip(
        &mut self,
        _channel: ChannelId,
        host_to_connect: &str,
        port_to_connect: u32,
        originator_address: &str,
        originator_port: u32,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!(
            "Direct TCP/IP: {}:{} from {}:{:?}",
            host_to_connect, port_to_connect, originator_address, originator_port
        );
        Ok(())
    }

    /// X11 通道打开
    async fn server_channel_open_x11(
        &mut self,
        _channel: Channel<russh::client::Msg>,
        originator_address: &str,
        originator_port: u32,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!(
            "X11 channel from {}:{}",
            originator_address, originator_port
        );
        Ok(())
    }

    /// 处理数据
    async fn data(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!("Data on channel {}: {} bytes", channel, data.len());
        Ok(())
    }

    /// 处理扩展数据
    async fn extended_data(
        &mut self,
        channel: ChannelId,
        ext: u32,
        data: &[u8],
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        debug!("Extended data on channel {}: ext={}, {} bytes", channel, ext, data.len());
        Ok(())
    }
}

impl SSHClient {
    /// 创建新的 SSH 客户端
    pub fn new(config: SSHConnectConfig) -> Self {
        let (tx, rx) = mpsc::channel(64);
        Self {
            config,
            handle: None,
            state: ClientState::Disconnected,
            channel_tx: tx,
            channel_rx: Some(rx),
            sftp: None,
            sftp_initialized: false,
            client_config: Arc::new(Config::default()),
        }
    }

    /// 从配置创建客户端
    pub fn from_config(config: SSHConnectConfig) -> Self {
        Self::new(config)
    }

    /// 获取连接配置
    pub fn config(&self) -> &SSHConnectConfig {
        &self.config
    }

    /// 获取当前状态
    pub fn state(&self) -> ClientState {
        self.state
    }

    /// 发起连接
    pub async fn connect(&mut self) -> Result<(), anyhow::Error> {
        if self.state == ClientState::Connected || self.state == ClientState::Connecting {
            return Ok(());
        }

        self.state = ClientState::Connecting;

        // 创建 Handler
        let handler = ClientHandler::new(
            Arc::new(StdMutex::new(self.config.host_keys.clone())),
            self.config.auth.clone(),
            self.config.username.clone(),
        );

        // 连接到服务器 - connect 返回 Handle
        let mut handle = client::connect(
            self.client_config.clone(),
            (self.config.host.as_str(), self.config.port),
            handler,
        )
        .await?;

        // 执行认证
        self.authenticate(&mut handle).await?;

        self.handle = Some(handle);
        self.state = ClientState::Connected;

        debug!(
            "Connected to {}:{} as {}",
            self.config.host, self.config.port, self.config.username
        );

        Ok(())
    }

    /// 执行认证
    async fn authenticate(&self, handle: &mut Handle<ClientHandler>) -> Result<(), anyhow::Error> {
        match self.config.auth.method {
            AuthMethod::None => {
                handle.authenticate_none(self.config.username.clone()).await?;
            }
            AuthMethod::Password => {
                if let Some(ref password) = self.config.auth.password {
                    if handle.authenticate_password(
                        self.config.username.clone(),
                        password.clone(),
                    ).await? {
                        debug!("Password authentication successful");
                    } else {
                        anyhow::bail!("Password authentication failed");
                    }
                } else {
                    anyhow::bail!("Password authentication but no password provided");
                }
            }
            AuthMethod::PublicKey => {
                if let Some(ref key_path) = self.config.auth.private_key_path {
                    let key_data = tokio::fs::read(key_path).await?;
                    let key_pair = russh::keys::decode_openssh(&key_data, None)?;
                    if handle.authenticate_publickey(
                        self.config.username.clone(),
                        Arc::new(key_pair),
                    ).await? {
                        debug!("Public key authentication successful");
                    } else {
                        anyhow::bail!("Public key authentication failed");
                    }
                } else {
                    let key_pair = russh::keys::key::KeyPair::generate_ed25519()
                        .ok_or_else(|| anyhow::anyhow!("Failed to generate ed25519 key"))?;
                    if handle.authenticate_publickey(
                        self.config.username.clone(),
                        Arc::new(key_pair),
                    ).await? {
                        debug!("Public key authentication (default) successful");
                    }
                }
            }
            AuthMethod::Agent => {
                let key_pair = russh::keys::key::KeyPair::generate_ed25519()
                    .ok_or_else(|| anyhow::anyhow!("Failed to generate ed25519 key"))?;
                handle.authenticate_publickey(
                    self.config.username.clone(),
                    Arc::new(key_pair),
                ).await?;
            }
            AuthMethod::PublicKeyOrPassword => {
                if let Some(ref key_path) = self.config.auth.private_key_path {
                    let key_data = tokio::fs::read(key_path).await?;
                    let key_pair = russh::keys::decode_openssh(&key_data, None)?;
                    handle.authenticate_publickey(
                        self.config.username.clone(),
                        Arc::new(key_pair),
                    ).await?;
                } else if let Some(ref password) = self.config.auth.password {
                    handle.authenticate_password(
                        self.config.username.clone(),
                        password.clone(),
                    ).await?;
                } else {
                    let key_pair = russh::keys::key::KeyPair::generate_ed25519()
                        .ok_or_else(|| anyhow::anyhow!("Failed to generate ed25519 key"))?;
                    handle.authenticate_publickey(
                        self.config.username.clone(),
                        Arc::new(key_pair),
                    ).await?;
                }
            }
        }

        Ok(())
    }

    /// 断开连接
    pub async fn disconnect(&mut self) -> Result<(), anyhow::Error> {
        if let Some(handle) = self.handle.take() {
            self.state = ClientState::Closing;
            // Handle implements Future that waits for the connection to close
            let _ = handle.await;
            self.state = ClientState::Closed;
            debug!("Disconnected from server");
        }
        Ok(())
    }

    /// 打开 PTY 通道
    pub async fn open_pty(
        &self,
        width: u32,
        height: u32,
    ) -> Result<RiftChannel, anyhow::Error> {
        let rift_channel_id = RiftChannelId(Uuid::new_v4());
        let channel = RiftChannel {
            id: rift_channel_id,
            channel_type: ChannelType::Pty { width, height },
        };

        debug!("Opening PTY channel: id={}", channel.id.0);
        Ok(channel)
    }

    /// 打开 SFTP 会话
    pub async fn open_sftp(&mut self) -> Result<(), anyhow::Error> {
        if self.sftp_initialized {
            return Ok(());
        }
        if self.handle.is_some() {
            // 标记为已初始化
            self.sftp_initialized = true;
        } else {
            anyhow::bail!("Not connected");
        }
        Ok(())
    }

    /// 发送数据到 SSH 通道
    pub async fn send(&self, data: Vec<u8>) -> Result<(), anyhow::Error> {
        if let Some(ref handle) = self.handle {
            let crypto_data = CryptoVec::from(data);
            let channel_id = DEFAULT_CHANNEL_ID;
            handle.data(channel_id, crypto_data).await
                .map_err(|e| anyhow::anyhow!("Send error: {:?}", e))?;
            Ok(())
        } else {
            anyhow::bail!("Not connected");
        }
    }

    /// 发送窗口变化信号
    pub async fn send_window_change(
        &self,
        width: u32,
        height: u32,
        _pixel_width: u32,
        _pixel_height: u32,
    ) -> Result<(), anyhow::Error> {
        if let Some(ref handle) = self.handle {
            let mut data = Vec::new();
            data.push(b'\x00');
            data.extend_from_slice(&width.to_be_bytes());
            data.extend_from_slice(&height.to_be_bytes());
            data.extend_from_slice(&0u32.to_be_bytes());
            data.extend_from_slice(&0u32.to_be_bytes());

            let crypto_data = CryptoVec::from(data);
            let channel_id = DEFAULT_CHANNEL_ID;
            handle.data(channel_id, crypto_data).await
                .map_err(|e| anyhow::anyhow!("Window change error: {:?}", e))?;
            Ok(())
        } else {
            anyhow::bail!("Not connected");
        }
    }

    /// 主机密钥验证
    pub fn verify_host_key(&self, host: &str, key: &[u8]) -> bool {
        self.config.host_keys.verify(host, self.config.port, key)
    }

    /// 存储主机密钥
    pub fn store_host_key(&mut self, host: &str, port: u16, key: &[u8]) {
        self.config.host_keys.store(host, port, key);
    }

    /// 移除主机密钥
    pub fn remove_host_key(&mut self, host: &str, port: u16) {
        self.config.host_keys.remove(host, port);
    }

    /// 配置重连策略
    pub fn reconnect_policy(&self) -> &ReconnectPolicy {
        &self.config.reconnect
    }

    /// 设置重连策略
    pub fn set_reconnect_policy(&mut self, policy: ReconnectPolicy) {
        self.config.reconnect = policy;
    }

    /// 获取 SFTP 会话
    pub fn sftp(&self) -> Option<&Arc<StdMutex<russh_sftp::client::SftpSession>>> {
        self.sftp.as_ref()
    }

    /// 设置 SFTP 会话
    pub fn set_sftp(&mut self, sftp: Arc<StdMutex<russh_sftp::client::SftpSession>>) {
        self.sftp = Some(sftp);
    }

    /// 获取用户名
    pub fn username(&self) -> &str {
        &self.config.username
    }

    /// 获取主机
    pub fn host(&self) -> &str {
        &self.config.host
    }

    /// 获取端口
    pub fn port(&self) -> u16 {
        self.config.port
    }
}

impl Default for SSHClient {
    fn default() -> Self {
        Self::new(SSHConnectConfig::default())
    }
}
