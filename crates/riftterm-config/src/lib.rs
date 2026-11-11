//! riftterm-config: 配置管理

pub mod model;
pub mod loader;
pub mod storage;

pub use model::{AppConfig, ConnectionProfile};
pub use loader::ConfigLoader;
pub use storage::ConfigStorage;
