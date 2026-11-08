//! The live SSH client.
//!
//! [`SshClient`] owns a dedicated tokio runtime and a background task that runs
//! russh's handshake, authentication, and the session channel's event loop. The
//! host side stays synchronous: it drives the session through std `mpsc`
//! channels bridged into the runtime by two threads, mirroring the ergonomics
//! of [`riftterm_local::PtySession`].
//!
//! ```text
//!   host ──write_input/resize──> std mpsc ─drainer──> tokio mpsc ─> controller task
//!   host <──try_recv───────────── std mpsc <─bridge── tokio mpsc <─ controller (Output/Close)
//! ```

use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use russh::keys::{load_secret_key, PrivateKeyWithHashAlg};
use russh::{client, ChannelMsg};

use crate::config::{AuthConfig, ConnectionState, SshError, SshSessionConfig};
use crate::handler::HostKeyHandler;

/// An event the host receives from the controller.
#[derive(Debug, Clone)]
pub enum SshEvent {
    /// Bytes produced by the remote shell; feed these into the terminal core.
    Output(Vec<u8>),
    /// The session ended (shell exited or peer disconnected).
    Disconnected,
}

/// A command from the host into the controller task.
enum Command {
    Write(Vec<u8>),
    Resize { rows: u16, cols: u16 },
    Disconnect,
}

/// A live SSH session: remote shell on a PTY, bridged into the host.
pub struct SshClient {
    // Keep the runtime alive for the lifetime of the client (the controller
    // task runs on it; never read directly).
    _runtime: tokio::runtime::Runtime,
    // Host → controller command pipe.
    command_tx: std::sync::mpsc::Sender<Command>,
    // controller → host event pipe.
    event_rx: std::sync::mpsc::Receiver<SshEvent>,
    state: Arc<Mutex<ConnectionState>>,
    // Hold the bridging threads so they are not dropped.
    _threads: Vec<JoinHandle<()>>,
}

impl SshClient {
    /// Connect, authenticate, and open an interactive shell of the given size.
    ///
    /// This performs the full SSH handshake synchronously (block_on inside the
    /// owned runtime) before returning, so a successful `connect` means a
    /// ready shell.
    pub fn connect(config: SshSessionConfig, rows: u16, cols: u16) -> Result<Self, SshError> {
        config.validate()?;

        let handler = HostKeyHandler {
            policy: config.policy.clone(),
            host: config.host.clone(),
            port: config.port,
        };

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|e| SshError::Connect(format!("failed to start runtime: {e}")))?;

        // tokio-side pipes (used by the controller) and std-side pipes (host).
        let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel::<Command>();
        let (event_tx, mut event_rx_tokio) = tokio::sync::mpsc::unbounded_channel::<SshEvent>();
        let (host_cmd_tx, host_cmd_rx) = std::sync::mpsc::channel::<Command>();
        let (host_event_tx, host_event_rx) = std::sync::mpsc::channel::<SshEvent>();

        // Host → tokio drainer thread.
        let drainer = std::thread::spawn(move || {
            while let Ok(cmd) = host_cmd_rx.recv() {
                if cmd_tx.send(cmd).is_err() {
                    break;
                }
            }
        });
        // tokio → host bridge thread.
        let bridge = std::thread::spawn(move || {
            while let Some(ev) = event_rx_tokio.blocking_recv() {
                if host_event_tx.send(ev).is_err() {
                    break;
                }
            }
        });

        let state: Arc<Mutex<ConnectionState>> = Arc::new(Mutex::new(ConnectionState::Connecting));
        // The controller task and the returned client each need a handle.
        let controller_state = state.clone();
        let client_state = state.clone();

        // Run the handshake on the runtime and hand the open channel to the
        // controller task.
        let mut channel = runtime.block_on(async move {
            *state.lock().unwrap() = ConnectionState::Connecting;
            let russh_config = Arc::new(client::Config::default());

            let mut handle = client::connect(russh_config, config.address(), handler).await?;

            *state.lock().unwrap() = ConnectionState::Authenticating;
            authenticate(&mut handle, &config).await?;

            *state.lock().unwrap() = ConnectionState::Ready;
            let channel = handle.channel_open_session().await?;
            channel
                .request_pty(false, "xterm", cols as u32, rows as u32, 0, 0, &[])
                .await?;
            channel.request_shell(true).await?;
            Ok::<_, SshError>(channel)
        })?;

        // Controller event loop, driven on the owned runtime.
        runtime.spawn(async move {
            loop {
                tokio::select! {
                    Some(cmd) = cmd_rx.recv() => match cmd {
                        Command::Write(bytes) => {
                            if channel.data_bytes(bytes).await.is_err() {
                                break;
                            }
                        }
                        Command::Resize { rows, cols } => {
                            let _ = channel
                                .window_change(cols as u32, rows as u32, 0, 0)
                                .await;
                        }
                        Command::Disconnect => {
                            let _ = channel.close().await;
                            break;
                        }
                    },
                    Some(msg) = channel.wait() => match msg {
                        ChannelMsg::Data { data } => {
                            let _ = event_tx.send(SshEvent::Output(data.to_vec()));
                        }
                        ChannelMsg::ExtendedData { data, .. } => {
                            let _ = event_tx.send(SshEvent::Output(data.to_vec()));
                        }
                        // End-of-channel signals: the shell exited or the peer
                        // closed the session.
                        ChannelMsg::Eof | ChannelMsg::Close | ChannelMsg::ExitStatus { .. } => break,
                        _ => {}
                    },
                    else => break,
                }
            }

            if let Ok(mut state) = controller_state.lock() {
                if *state == ConnectionState::Ready {
                    *state = ConnectionState::Closed;
                }
            }
            let _ = event_tx.send(SshEvent::Disconnected);
            let _ = channel.close().await;
        });

        Ok(Self {
            _runtime: runtime,
            command_tx: host_cmd_tx,
            event_rx: host_event_rx,
            state: client_state,
            _threads: vec![drainer, bridge],
        })
    }

    /// Forward bytes (keystrokes, paste) to the remote shell. No-op on empty.
    pub fn write_input(&self, bytes: &[u8]) {
        if !bytes.is_empty() {
            let _ = self.command_tx.send(Command::Write(bytes.to_vec()));
        }
    }

    /// Notify the remote shell of a new terminal size.
    pub fn resize(&self, rows: u16, cols: u16) {
        let _ = self.command_tx.send(Command::Resize { rows, cols });
    }

    /// Pop the next available event without blocking.
    pub fn try_recv(&self) -> Option<SshEvent> {
        self.event_rx.try_recv().ok()
    }

    /// The current connection state.
    pub fn state(&self) -> ConnectionState {
        self.state.lock().unwrap().clone()
    }

    /// Ask the remote session to close.
    pub fn disconnect(&self) {
        let _ = self.command_tx.send(Command::Disconnect);
    }
}

/// Perform authentication using the configured [`AuthConfig`].
async fn authenticate(handle: &mut client::Handle<HostKeyHandler>, config: &SshSessionConfig) -> Result<(), SshError> {
    match &config.auth {
        AuthConfig::Password { username, password } => {
            let result = handle.authenticate_password(username.as_str(), password.as_str()).await?;
            if result.success() {
                Ok(())
            } else {
                Err(SshError::Auth("password authentication rejected".into()))
            }
        }
        AuthConfig::PublicKey { key_path, passphrase } => {
            let key = load_secret_key(key_path, passphrase.as_deref())
                .map_err(|e| SshError::Auth(format!("cannot load private key: {e}")))?;
            let key_with_hash = PrivateKeyWithHashAlg::new(
                Arc::new(key),
                handle
                    .best_supported_rsa_hash()
                    .await
                    .map_err(|e| SshError::Auth(format!("key negotiation failed: {e}")))?
                    .flatten(),
            );
            let result = handle
                .authenticate_publickey(config.username.as_str(), key_with_hash)
                .await?;
            if result.success() {
                Ok(())
            } else {
                Err(SshError::Auth("public-key authentication rejected".into()))
            }
        }
    }
}
