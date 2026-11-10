//! 平台特定实现

#[cfg(windows)]
pub mod windows {
    pub fn default_command() -> &'static str {
        "cmd"
    }

    pub fn default_cwd() -> Option<String> {
        std::env::current_dir().ok().map(|p| p.to_string_lossy().to_string())
    }
}

#[cfg(unix)]
pub mod unix_impl {
    pub fn default_command() -> &'static str {
        "bash"
    }

    pub fn default_cwd() -> Option<String> {
        std::env::current_dir().ok().map(|p| p.to_string_lossy().to_string())
    }
}

/// 获取默认命令
pub fn default_command() -> &'static str {
    if cfg!(windows) {
        "cmd"
    } else {
        "bash"
    }
}
