//! Edit-time domain validation. Loading old configurations does not invoke it.
use crate::models::{ConnectionUsernameSource, SavedPassword};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionValidationError {
    PortInvalid,
    MissingAccount,
    UsernameRequired,
    BaudRateInvalid,
    PostLoginCommandRequired,
    PostLoginDelayInvalid,
    SftpShellDetectionTimeoutInvalid,
}

pub struct AccountSelection<'a> {
    pub reference: Option<&'a str>,
    pub require_saved_password: bool,
    pub username: &'a str,
    pub username_source: ConnectionUsernameSource,
    pub uses_account_identity: bool,
    pub ssh: bool,
}
pub fn validate_account_selection(
    selection: AccountSelection<'_>,
    accounts: &[SavedPassword],
) -> Result<(), ConnectionValidationError> {
    let account = selection
        .reference
        .and_then(|id| accounts.iter().find(|entry| entry.id == id));
    if (selection.reference.is_some() || selection.require_saved_password) && account.is_none() {
        return Err(ConnectionValidationError::MissingAccount);
    }
    let account_username = account
        .map(|entry| entry.username.trim())
        .filter(|value| !value.is_empty());
    let username = if selection.uses_account_identity
        && selection.username_source == ConnectionUsernameSource::Account
    {
        account_username.unwrap_or(selection.username.trim())
    } else {
        selection.username.trim()
    };
    if selection.ssh && username.is_empty() {
        return Err(ConnectionValidationError::UsernameRequired);
    }
    Ok(())
}
pub fn parse_port(value: &str) -> Result<u16, ConnectionValidationError> {
    value
        .trim()
        .parse::<u16>()
        .ok()
        .filter(|port| *port != 0)
        .ok_or(ConnectionValidationError::PortInvalid)
}
pub fn validate_baud_rate(value: u32) -> Result<(), ConnectionValidationError> {
    if (1..=4_000_000).contains(&value) {
        Ok(())
    } else {
        Err(ConnectionValidationError::BaudRateInvalid)
    }
}
pub fn validate_post_login_command(
    enabled: bool,
    command: &str,
) -> Result<(), ConnectionValidationError> {
    if enabled && command.trim().is_empty() {
        Err(ConnectionValidationError::PostLoginCommandRequired)
    } else {
        Ok(())
    }
}
pub fn validate_post_login_delay(delay: u64) -> Result<(), ConnectionValidationError> {
    if delay > 60_000 {
        Err(ConnectionValidationError::PostLoginDelayInvalid)
    } else {
        Ok(())
    }
}
pub fn validate_sftp_detection_timeout(timeout: u64) -> Result<(), ConnectionValidationError> {
    if (100..=60_000).contains(&timeout) {
        Ok(())
    } else {
        Err(ConnectionValidationError::SftpShellDetectionTimeoutInvalid)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AccountSelection, ConnectionValidationError, parse_port, validate_account_selection,
        validate_baud_rate, validate_post_login_command, validate_post_login_delay,
        validate_sftp_detection_timeout,
    };
    use crate::models::{ConnectionUsernameSource, SavedPassword};

    #[test]
    fn account_identity_falls_back_without_requiring_a_secret_to_be_loaded() {
        let mut accounts = vec![SavedPassword {
            id: "account".into(),
            sort_order: 0,
            name: "fixture".into(),
            username: "  operator  ".into(),
            password: None,
            has_password: true,
        }];
        let selection = |reference, username| AccountSelection {
            reference,
            username,
            require_saved_password: true,
            username_source: ConnectionUsernameSource::Account,
            uses_account_identity: true,
            ssh: true,
        };
        assert_eq!(
            validate_account_selection(selection(Some("account"), ""), &accounts),
            Ok(())
        );
        assert_eq!(
            validate_account_selection(selection(Some("missing"), "fallback"), &accounts),
            Err(ConnectionValidationError::MissingAccount)
        );
        accounts[0].username = " ".into();
        assert_eq!(
            validate_account_selection(selection(Some("account"), "fallback"), &accounts),
            Ok(())
        );
        assert_eq!(
            validate_account_selection(selection(Some("account"), " "), &accounts),
            Err(ConnectionValidationError::UsernameRequired)
        );
        assert_eq!(
            validate_account_selection(selection(None, "fallback"), &accounts),
            Err(ConnectionValidationError::MissingAccount)
        );
    }

    #[test]
    fn numeric_edit_limits_preserve_inclusive_boundaries() {
        assert_eq!(parse_port(" 65535 "), Ok(65535));
        for value in ["", "0", "65536", "-1"] {
            assert!(parse_port(value).is_err());
        }
        for value in [1, 4_000_000] {
            assert!(validate_baud_rate(value).is_ok());
        }
        for value in [0, 4_000_001] {
            assert!(validate_baud_rate(value).is_err());
        }
        for delay in [0, 60_000] {
            assert!(validate_post_login_delay(delay).is_ok());
        }
        assert!(validate_post_login_delay(60_001).is_err());
        for timeout in [100, 60_000] {
            assert!(validate_sftp_detection_timeout(timeout).is_ok());
        }
        for timeout in [99, 60_001] {
            assert!(validate_sftp_detection_timeout(timeout).is_err());
        }
    }

    #[test]
    fn post_login_command_stays_required_when_enabled() {
        assert!(validate_post_login_command(false, " ").is_ok());
        assert!(validate_post_login_command(true, " ").is_err());
    }
}
