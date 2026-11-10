//! riftterm-platform: 平台抽象层

pub mod clipboard;
pub mod keyring;
pub mod window;
pub mod platform;

pub use clipboard::Clipboard;
pub use keyring::KeyRing;
pub use window::WindowManager;
