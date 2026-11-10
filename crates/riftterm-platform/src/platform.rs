//! 平台检测

/// 当前运行平台
pub fn current_platform() -> Platform {
    #[cfg(windows)]
    return Platform::Windows;
    #[cfg(target_os = "macos")]
    return Platform::MacOS;
    #[cfg(target_os = "linux")]
    return Platform::Linux;
    #[cfg(target_os = "freebsd")]
    return Platform::FreeBSD;
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "freebsd", windows)))]
    return Platform::Unknown;
}

/// 运行平台
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    MacOS,
    Linux,
    FreeBSD,
    Unknown,
}

impl Platform {
    pub fn name(&self) -> &'static str {
        match self {
            Platform::Windows => "Windows",
            Platform::MacOS => "macOS",
            Platform::Linux => "Linux",
            Platform::FreeBSD => "FreeBSD",
            Platform::Unknown => "Unknown",
        }
    }
}
