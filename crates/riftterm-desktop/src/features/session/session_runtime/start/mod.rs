//! Saved-session dispatch and desktop-owned configuration adapters.
mod config;
mod dispatch;
mod ssh_start;
pub(in crate::features) use config::SshSessionConfigBuildContext;
pub(in crate::features) use config::credentials::telnet_account_reference_id;

#[cfg(test)]
mod non_ftp_credential_tests;
#[cfg(test)]
mod request_tests;

#[cfg(test)]
mod ftp_tests;
