use super::ConnectionTestSuccess;
use super::credentials::{ftp_login_from_draft, telnet_config_from_draft};
use super::errors::{
    ConnectionTestError, classify_ssh_failure, classify_telnet_failure, ftp_test_error,
};
use crate::features::session::SshSessionConfigBuildContext;
use riftterm_core::{ConnectionType, SavedConnection};
use riftterm_files::ftp::{
    FtpConfig, FtpFileService, FtpFilenameEncodingMode, FtpPassiveMode, FtpSecurityMode,
    FtpTlsVersion,
};
use riftterm_transport::connection_attempt::ConnectionAttempt;
use riftterm_transport::{SerialSessionConfig, TelnetProbeOutcome};
use rust_i18n::t;
use std::time::Duration;

pub(super) fn run_connection_test(
    connection: &SavedConnection,
    context: &SshSessionConfigBuildContext,
    attempt: ConnectionAttempt,
) -> Result<ConnectionTestSuccess, ConnectionTestError> {
    // A removed type has no transport left to authenticate against; the
    // typed error keeps the notice localized instead of a hardcoded string.
    if connection.config.is_unsupported_in_this_build() {
        return Err(ConnectionTestError::Unsupported);
    }
    let mut context = context.clone();
    context.persist_known_hosts = false;
    context.attempt = attempt.clone();
    attempt.check()?;
    match &connection.config {
        ConnectionType::Et { et, .. } => {
            let mut draft = connection.clone();
            draft.id = riftterm_core::uuid();
            let mut ssh = context.build_config(&draft)?;
            ssh.bind_attempt(attempt.clone());
            ssh.post_login = None;
            ssh.terminal_shell_integration = false;
            ssh.runtime_mode = riftterm_core::models::ssh_runtime::SshRuntimeMode::Standard;
            let handle = riftterm_transport::open_ssh_multiplex_handle(ssh.clone())
                .map_err(|error| classify_ssh_failure(&format!("{error:#}")))?;
            let manager = riftterm_transport::SessionManager::new();
            let result = manager.create_et_session(
                riftterm_transport::et::EtSessionConfig {
                    ssh,
                    settings: et.clone(),
                },
                handle.clone(),
            );
            if let Ok(info) = &result {
                let _ = manager.close(&info.id);
            }
            let _ = handle.disconnect();
            attempt.check()?;
            result.map_err(|error| ConnectionTestError::from(error.to_string()))?;
            Ok(ConnectionTestSuccess::EtConnected)
        }
        // A browser connection has no transport to authenticate against: the
        // address is validated by the editor and opened by the desktop, so a
        // "connection test" has nothing to measure.
        ConnectionType::Browser { .. } => Err("browser connections have no connection test"
            .to_string()
            .into()),
        ConnectionType::Ssh { host, port, .. } | ConnectionType::Mosh { host, port, .. } => {
            // The builder normally refreshes a saved connection by id. A test
            // must use the draft, including unsaved edits, so give it an id
            // that cannot resolve and let the passed snapshot win.
            let mut draft = connection.clone();
            draft.id = riftterm_core::uuid();
            let mut config = context.build_config(&draft)?;
            // Without a route the host is resolved locally, so report a bad
            // name instead of the transport's generic "Disconnected". A proxied
            // or jumped host is resolved remotely and must not be checked here.
            if config.proxy.is_none() && config.proxy_jump.is_none() {
                use std::net::ToSocketAddrs as _;
                match (host.as_str(), *port).to_socket_addrs() {
                    Ok(addresses) => {
                        if addresses.count() == 0 {
                            return Err(format!("could not resolve {host}:{port}").into());
                        }
                    }
                    Err(error) => {
                        return Err(format!("could not resolve {host}:{port}: {error}").into());
                    }
                }
            }
            config.bind_attempt(attempt.clone());
            let handle = riftterm_transport::open_ssh_multiplex_handle(config)
                .map_err(|error| classify_ssh_failure(&format!("{error:#}")))?;
            let cancelled = attempt.is_cancelled();
            let _ = handle.disconnect();
            if cancelled {
                return Err(ConnectionTestError::Cancelled);
            }
            Ok(ConnectionTestSuccess::SshAuthenticated)
        }
        ConnectionType::Telnet { .. } => {
            let config = telnet_config_from_draft(connection, &context)?;
            match riftterm_transport::probe_telnet_connection(&config, &attempt)
                .map_err(|message| classify_telnet_failure(&message))?
            {
                TelnetProbeOutcome::Reachable => Ok(ConnectionTestSuccess::TcpReachable),
                TelnetProbeOutcome::Authenticated => Ok(ConnectionTestSuccess::TelnetAuthenticated),
            }
        }
        ConnectionType::Ftp {
            host,
            port,
            username,
            initial_directory,
            passive_mode,
            ftp_filename_encoding_mode,
            ftp_filename_encoding,
            ftp_ascii_mode,
            ftp_security_mode,
            ftp_tls_version,
            connect_timeout_ms,
            ..
        } => {
            let login = ftp_login_from_draft(connection, username, &context)?;
            let config = FtpConfig {
                host: host.clone(),
                port: *port,
                initial_directory: initial_directory.clone(),
                connect_timeout: Duration::from_millis((*connect_timeout_ms).clamp(1_000, 120_000)),
                passive_mode: FtpPassiveMode::parse(passive_mode),
                filename_encoding_mode: FtpFilenameEncodingMode::parse(ftp_filename_encoding_mode),
                filename_encoding: ftp_filename_encoding.clone(),
                ascii_mode: *ftp_ascii_mode,
                security_mode: FtpSecurityMode::parse(ftp_security_mode)
                    .map_err(|error| error.to_string())?,
                tls_version: FtpTlsVersion::parse(ftp_tls_version)
                    .map_err(|error| error.to_string())?,
            };
            let cancel = attempt.clone();
            let service =
                FtpFileService::connect_with_cancel(config, login, move || cancel.is_cancelled())
                    .map_err(|error| ftp_test_error(&error))?;
            service.disconnect();
            Ok(ConnectionTestSuccess::FtpAuthenticated)
        }
        // Remote-desktop types have no probe left; the typed error keeps the
        // notice localized until core validation marks them unsupported.
        ConnectionType::Rdp { .. } | ConnectionType::Vnc { .. } | ConnectionType::Spice { .. } => {
            Err(ConnectionTestError::Unsupported)
        }
        ConnectionType::Serial {
            port_name,
            baud_rate,
            data_bits,
            parity,
            flow_control,
            stop_bits,
            backspace_mode,
            encoding,
            ..
        } => {
            if port_name.trim().is_empty() {
                return Err(t!("dialog.testConnectionSerialPortRequired")
                    .to_string()
                    .into());
            }
            let config = SerialSessionConfig {
                name: connection.name.clone(),
                port_name: port_name.clone(),
                baud_rate: *baud_rate,
                data_bits: *data_bits,
                parity: parity.clone(),
                flow_control: *flow_control,
                stop_bits: stop_bits.clone(),
                backspace_mode: backspace_mode.clone(),
                encoding: encoding.clone(),
            };
            riftterm_transport::probe_serial_connection(&config).map_err(|error| {
                t!(
                    "dialog.testConnectionSerialOpenFailed",
                    port = port_name.as_str(),
                    error = error
                )
                .to_string()
            })?;
            attempt.check()?;
            Ok(ConnectionTestSuccess::SerialOpened)
        }
        // Android connections have no transport left to probe; the unsupported
        // guard above rejects them first, so this arm only keeps the match total.
        ConnectionType::Adb { .. } => Err(ConnectionTestError::Unsupported),
        ConnectionType::LocalTerminal { .. } => {
            Err(t!("dialog.testConnectionUnavailable").to_string().into())
        }
    }
}
