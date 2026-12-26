//! Transitional native-component launch support.
//!
//! Native component installation was removed with the plugin subsystem. The
//! remote-desktop and Android phases still route helper acquisition through
//! `ensure_native_component`; this stub keeps those call sites untouched until
//! their phases delete them together with this module. Test fixtures model an
//! already-acquired component; production builds always report the helper as
//! missing because nothing installs it anymore.
use gpui::Context;
use riftterm_core::native_protocol::{NativeComponentId, NativeLaunch};

use super::RiftTermApp;

/// Error surfaced to `ensure_native_component` completion callbacks. The removed
/// plugin subsystem exposed a richer error; the surviving call sites only read
/// `message`.
pub(crate) struct NativeLaunchError {
    pub message: String,
}

impl RiftTermApp {
    pub(in crate::features) fn ensure_native_component(
        &mut self,
        _id: NativeComponentId,
        valid: impl Fn(&Self) -> bool + 'static,
        complete: impl FnOnce(&mut Self, Result<NativeLaunch, NativeLaunchError>, &mut Context<Self>)
        + 'static,
        cx: &mut Context<Self>,
    ) {
        let result = match self.native_launch_fixture.clone() {
            Some(launch) if valid(self) => Ok(launch),
            Some(_) => Err(NativeLaunchError {
                message: "Native component request cancelled".to_string(),
            }),
            None => Err(NativeLaunchError {
                message: "Native component helper is unavailable".to_string(),
            }),
        };
        complete(self, result, cx);
    }
}
