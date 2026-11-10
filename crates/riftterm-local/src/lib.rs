//! riftterm-local: 本地 Shell / PTY

pub mod pty;
pub mod process;
pub mod platform;

pub use pty::LocalPTY;
pub use process::ProcessInfo;
