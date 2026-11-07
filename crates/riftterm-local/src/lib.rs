//! `riftterm-local` — local process PTY backend.
//!
//! This crate owns the *transport* between a terminal host and a child shell:
//! it spawns a process on a pseudo-terminal, streams the child's output bytes
//! out, and forwards host input bytes back in. It deliberately depends on
//! nothing but the standard library (plus `libc` on Unix), so it stays a
//! portable, GPUI-free layer.
//!
//! ## Layout
//!
//! * [`Pty`] is the platform abstraction. Windows is backed by ConPTY, Unix by
//!   `forkpty`; both are selected by [`spawn_local`].
//! * [`PtySession`] owns a [`Pty`] plus a background drain thread that pushes
//!   output into an `mpsc` channel, exposing the ergonomic `write` / `resize` /
//!   `recv` / `wait` surface a host drives.
//!
//! ## Pipeline
//!
//! ```text
//! spawn_local(spec) → PtySession
//!   • drain thread:  Pty::read → channel → host Terminal::feed(bytes)
//!   • host input:    session.write(bytes) → Pty::write → child stdin
//!   • resize:        session.resize(rows, cols) → Pty::resize
//! ```

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;

/// A local process to spawn on a pseudo-terminal.
///
/// Defaults to the user's interactive shell (`cmd.exe` on Windows, `$SHELL`
/// otherwise) at 24×80.
#[derive(Debug, Clone)]
pub struct PtySpec {
    /// Executable path, e.g. `cmd.exe` or `/bin/bash`.
    pub command: String,
    /// Arguments passed after the command.
    pub args: Vec<String>,
    /// Extra environment variables merged into the child's environment.
    pub env: Vec<(String, String)>,
    /// Working directory for the child.
    pub cwd: Option<String>,
    /// Initial terminal size, 1-based.
    pub rows: u16,
    pub cols: u16,
}

impl Default for PtySpec {
    fn default() -> Self {
        Self {
            command: default_shell_command(),
            args: default_shell_args(),
            env: Vec::new(),
            cwd: None,
            rows: 24,
            cols: 80,
        }
    }
}

#[cfg(windows)]
fn default_shell_command() -> String {
    std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".to_string())
}

#[cfg(windows)]
fn default_shell_args() -> Vec<String> {
    Vec::new()
}

#[cfg(not(windows))]
fn default_shell_command() -> String {
    std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string())
}

#[cfg(not(windows))]
fn default_shell_args() -> Vec<String> {
    // `-i` keeps the shell interactive so prompt/PS1 output is produced.
    vec!["-i".to_string()]
}

/// Result of a blocking [`Pty::read`] call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadOutcome {
    /// At least one output byte was available. The buffer holds exactly the
    /// bytes read (a fresh `Vec`, since [`Pty::read`] is opaque about length).
    Output(Vec<u8>),
    /// The child has terminated and its output pipe is drained. The drain
    /// thread turns this into session completion.
    Ended,
}

/// A platform pseudo-terminal. All methods are safe to call from the drain
/// thread; [`Pty::write`] is safe from any thread. Every backend is both
/// `Send` and `Sync`, so a single [`Pty`] may be shared between the drain
/// thread and the host.
pub trait Pty: Send + Sync {
    /// Forward raw bytes (keystrokes, paste) to the child.
    fn write(&self, bytes: &[u8]);

    /// Resize the underlying terminal to `rows`×`cols` (1-based).
    fn resize(&self, rows: u16, cols: u16);

    /// Block until output is available or the child ends. Returns the bytes
    /// read on [`ReadOutcome::Output`].
    fn read(&self, buf: &mut [u8]) -> ReadOutcome;

    /// Exit code if the child has terminated, else `None`.
    fn try_wait(&self) -> Option<i32>;

    /// Force-kill the child (Ctrl-C / TerminateProcess equivalent).
    fn kill(&self);
}

/// An owned [`Pty`] plus its background drain thread.
///
/// Output is delivered on an unbounded channel drained by [`PtySession::recv`];
/// the drain loop also tears down the channel when the child exits, so `recv`
/// returns `None` once the session is over.
pub struct PtySession {
    pty: Arc<dyn Pty>,
    output: Receiver<Vec<u8>>,
    exit: JoinHandle<Option<i32>>,
}

impl PtySession {
    /// Spawn `spec` and start draining output in a background thread.
    pub fn spawn(spec: PtySpec) -> Result<Self, Box<dyn std::error::Error>> {
        let pty = spawn_local(spec)?; // Arc<dyn Pty>

        let (tx, rx) = mpsc::channel::<Vec<u8>>();
        let exit = {
            let pty = pty.clone();
            std::thread::spawn(move || drain_output(pty, tx))
        };

        Ok(Self { pty, output: rx, exit })
    }

    /// Forward keystrokes / paste to the child.
    pub fn write(&self, bytes: &[u8]) {
        self.pty.write(bytes);
    }

    /// Resize the child's terminal.
    pub fn resize(&self, rows: u16, cols: u16) {
        self.pty.resize(rows, cols);
    }

    /// Return the most recent output chunk, if any is buffered.
    pub fn recv(&self) -> Option<Vec<u8>> {
        self.output.try_recv().ok()
    }

    /// Poll for exit without joining. Returns the child's exit code.
    pub fn try_wait(&self) -> Option<i32> {
        self.pty.try_wait()
    }

    /// Block until the child exits and return its exit code.
    pub fn wait(self) -> Option<i32> {
        drop(self.output);
        self.exit.join().ok().flatten()
    }
}

/// Drain a [`Pty`] into `tx` until it ends. Returns the child exit code.
fn drain_output(pty: Arc<dyn Pty>, tx: Sender<Vec<u8>>) -> Option<i32> {
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let outcome = pty.read(&mut buf);
        match outcome {
            ReadOutcome::Output(data) => {
                if data.is_empty() {
                    continue;
                }
                if tx.send(data).is_err() {
                    // Recv half dropped — stop draining.
                    return None;
                }
            }
            ReadOutcome::Ended => {
                return pty.try_wait();
            }
        }
    }
}

/// Select the platform backend and spawn a [`Pty`].
fn spawn_local(spec: PtySpec) -> Result<Arc<dyn Pty>, Box<dyn std::error::Error>> {
    #[cfg(windows)]
    {
        Ok(Arc::new(conpty::WinConpty::new(spec)?))
    }
    #[cfg(not(windows))]
    {
        Ok(Arc::new(unix_pty::UnixPty::new(spec)?))
    }
}

#[cfg(windows)]
mod conpty;
#[cfg(not(windows))]
mod unix_pty;
