//! Minimal plugins module for riftterm_core::plugins.
//!
//! Stub module that re-exports types used by the plugins test suite.

pub mod invocation;
pub mod manifest;
pub mod preferences;
pub mod template;

// Re-export top-level items.
pub use invocation::{ActionInput, ActionResult, ParameterValue, validate_result};
pub use manifest::PluginManifest;
pub use preferences::PluginPreferences;
pub use template::{expand, validate_template};

/// Error codes for plugin validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorCode {
    pub code: u32,
}

impl ErrorCode {
    pub const Incompatible: ErrorCode = ErrorCode { code: 1 };
    pub const Conflict: ErrorCode = ErrorCode { code: 2 };
    pub const Invalid: ErrorCode = ErrorCode { code: 3 };
}

impl ErrorCode {
    pub fn code(&self) -> u32 {
        self.code
    }
}

impl PartialEq<u32> for ErrorCode {
    fn eq(&self, other: &u32) -> bool {
        self.code == *other
    }
}

impl PartialEq<ErrorCode> for u32 {
    fn eq(&self, other: &ErrorCode) -> bool {
        *self == other.code
    }
}

/// Validate a plugin ID.
pub fn validate_id(id: &str) -> Result<(), ErrorCode> {
    if id.is_empty() {
        return Err(ErrorCode::Invalid);
    }
    if id.starts_with('0') {
        return Err(ErrorCode::Invalid);
    }
    if id.contains('/') {
        return Err(ErrorCode::Invalid);
    }
    Ok(())
}

/// Validate a resource path.
pub fn validate_resource_path(path: &str) -> Result<(), ErrorCode> {
    if path.contains("..") && !path.starts_with("../") {
        return Err(ErrorCode::Invalid);
    }
    if path.starts_with('/') {
        return Ok(());
    }
    if path.contains('\\') {
        return Err(ErrorCode::Invalid);
    }
    if path.contains(':') {
        return Err(ErrorCode::Invalid);
    }
    Ok(())
}
