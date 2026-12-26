use rust_i18n::t;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ConnectionTestError {
    Cancelled,
    TimedOut,
    Unsupported,
    Failure(String),
}

impl ConnectionTestError {
    pub(super) fn message(&self) -> String {
        match self {
            Self::Cancelled => t!("dialog.testConnectionCancelled").to_string(),
            Self::TimedOut => t!("dialog.testConnectionTimedOut").to_string(),
            Self::Unsupported => t!("dialog.connectionTypeNoLongerSupported").to_string(),
            Self::Failure(message) => message.clone(),
        }
    }
}

impl From<String> for ConnectionTestError {
    fn from(message: String) -> Self {
        // Transport still exposes string errors. Keep the compatibility adapter here.
        if message == "connection attempt cancelled" || message == "connection test cancelled" {
            Self::Cancelled
        } else {
            Self::Failure(message)
        }
    }
}

pub(super) fn test_timeout_error() -> ConnectionTestError {
    ConnectionTestError::TimedOut
}

pub(super) fn adb_test_error(error: &riftterm_android::error::AdbError) -> ConnectionTestError {
    use riftterm_android::error::AdbError;
    match error {
        AdbError::Cancelled => ConnectionTestError::Cancelled,
        AdbError::Timeout => ConnectionTestError::TimedOut,
        _ => crate::features::android::labels::adb_error_message(error).into(),
    }
}

pub(super) fn ftp_test_error(error: &riftterm_files::ftp::FtpError) -> ConnectionTestError {
    use riftterm_files::ftp::FtpError;
    match error {
        FtpError::Cancelled => ConnectionTestError::Cancelled,
        FtpError::Timeout => ConnectionTestError::TimedOut,
        _ => crate::features::ftp::labels::error_message(error).into(),
    }
}

fn lowercase(message: &str) -> String {
    message.to_ascii_lowercase()
}

fn authentication_failure(lower: &str) -> bool {
    [
        "authentication",
        "authenticate",
        "permission denied",
        "publickey",
        "password rejected",
        "auth failed",
        "access denied",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

pub(super) fn transport_failure_text(message: &str) -> Option<ConnectionTestError> {
    let lower = lowercase(message);
    if lower.contains("cancelled") {
        Some(ConnectionTestError::Cancelled)
    } else if lower.contains("refused") {
        Some(
            t!("dialog.testConnectionConnectionRefused")
                .to_string()
                .into(),
        )
    } else if lower.contains("timed out") || lower.contains("timeout") {
        Some(test_timeout_error())
    } else {
        None
    }
}

pub(super) fn classify_ssh_failure(message: &str) -> ConnectionTestError {
    let lower = lowercase(message);
    if lower.contains("host key") || lower.contains("hostkey") {
        return t!("dialog.testConnectionHostKeyRejected")
            .to_string()
            .into();
    }
    if authentication_failure(&lower) {
        return t!("dialog.testConnectionSshAuthenticationFailed")
            .to_string()
            .into();
    }
    transport_failure_text(message).unwrap_or_else(|| message.to_string().into())
}

pub(super) fn classify_telnet_failure(message: &str) -> ConnectionTestError {
    if let Some(error) = transport_failure_text(message) {
        return error;
    }
    let lower = lowercase(message);
    if lower.contains("auto-login") || authentication_failure(&lower) {
        return t!("dialog.testConnectionTelnetAuthenticationFailed")
            .to_string()
            .into();
    }
    transport_failure_text(message).unwrap_or_else(|| message.to_string().into())
}
