pub(crate) mod app_icon;
pub(crate) mod privacy_lock;

#[cfg(target_os = "linux")]
pub(crate) mod linux;

#[cfg(all(target_os = "macos", not(test)))]
pub(crate) mod macos;

#[cfg(windows)]
pub(crate) mod windows;

#[cfg(windows)]
pub(crate) mod windows_acl;

/// Whether this build can register RiftTerm for the current user's login.
pub(crate) const fn launch_at_login_supported() -> bool {
    cfg!(windows)
}

/// Register or unregister the current executable for the current user's login.
/// The operation is deliberately kept behind the platform boundary so settings
/// state never needs to know about registry details.
pub(crate) fn set_launch_at_login(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        windows::set_launch_at_login(enabled).map_err(|error| error.to_string())
    }

    #[cfg(not(windows))]
    {
        let _ = enabled;
        Err("launch at login is only available on Windows".to_string())
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct WindowMaterialCapabilities {
    pub transparent: bool,
    pub blurred: bool,
}

/// Probe once outside rendering. GPUI exposes no result for applying a material,
/// so these describe known support, not confirmation of the visible effect.
pub(crate) fn window_material_capabilities() -> WindowMaterialCapabilities {
    static CAPABILITIES: std::sync::OnceLock<WindowMaterialCapabilities> =
        std::sync::OnceLock::new();
    *CAPABILITIES.get_or_init(|| {
        #[cfg(windows)]
        {
            windows::window_material_capabilities()
        }
        #[cfg(target_os = "macos")]
        {
            WindowMaterialCapabilities {
                transparent: true,
                blurred: true,
            }
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            WindowMaterialCapabilities {
                transparent: false,
                blurred: false,
            }
        }
    })
}

/// Allow native menus to follow the system theme before creating UI windows.
pub fn init_native_menu_theme() {
    #[cfg(windows)]
    windows::enable_native_menu_dark_mode();
}
