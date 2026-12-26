//! Desktop draft defaults and input registry identity. These do not execute patches.
use super::fields::BatchFieldKey;
use super::{ASSET_BATCH_SELECT_PREFIX, ASSET_BATCH_TEXT_PREFIX};
use crate::models::ConnectionKindTab;
use gpui::SharedString;

pub(in crate::features) fn batch_field_text_input_id(field: BatchFieldKey) -> SharedString {
    SharedString::from(format!("{ASSET_BATCH_TEXT_PREFIX}{}", field.key()))
}

pub(in crate::features) fn batch_field_select_id(field: BatchFieldKey) -> SharedString {
    SharedString::from(format!("{ASSET_BATCH_SELECT_PREFIX}{}", field.key()))
}

pub(in crate::features) fn batch_field_default_value(
    field: BatchFieldKey,
    kind: ConnectionKindTab,
) -> Option<String> {
    let value = match field {
        BatchFieldKey::EtServerPath => "etterminal".to_string(),
        BatchFieldKey::MoshServerPath => "mosh-server".to_string(),
        BatchFieldKey::EtTcpHost => "".to_string(),
        BatchFieldKey::MoshUdpHost => "".to_string(),
        BatchFieldKey::EtTcpPort => "2022".to_string(),
        BatchFieldKey::MoshPortStart => "60000".to_string(),
        BatchFieldKey::MoshPortEnd => "61000".to_string(),
        BatchFieldKey::MoshPrediction => "adaptive".to_string(),

        BatchFieldKey::Port => kind.batch_kind().default_port().to_string(),
        BatchFieldKey::Username => {
            if matches!(kind, ConnectionKindTab::Ssh) {
                "root".to_string()
            } else {
                String::new()
            }
        }
        BatchFieldKey::Backspace => match kind {
            ConnectionKindTab::Ssh | ConnectionKindTab::Telnet => "del".to_string(),
            ConnectionKindTab::Serial => "ctrl_h".to_string(),
            _ => return None,
        },
        BatchFieldKey::Encoding
        | BatchFieldKey::SftpFilenameEncoding
        | BatchFieldKey::FtpFilenameEncoding => String::new(),
        BatchFieldKey::SshProfile => "standard".to_string(),
        BatchFieldKey::AuthMode => "password".to_string(),
        BatchFieldKey::TerminalType => String::new(),
        BatchFieldKey::SftpCwdFollow => "rc_file".to_string(),
        BatchFieldKey::SftpPipelineDepth => return None,
        BatchFieldKey::SftpShellTimeout => {
            riftterm_core::models::default_sftp_shell_detection_timeout_ms().to_string()
        }
        BatchFieldKey::PostLoginDelay => "1000".to_string(),
        BatchFieldKey::SshAlgorithmMode => "secure".to_string(),
        BatchFieldKey::TelnetKeepAlive => {
            riftterm_core::models::DEFAULT_TELNET_KEEP_ALIVE_INTERVAL_SECS.to_string()
        }
        BatchFieldKey::TelnetEnterMode => riftterm_core::models::default_telnet_enter_mode(),
        BatchFieldKey::TelnetAutoLoginTimeout => {
            riftterm_core::models::default_telnet_auto_login_timeout_ms().to_string()
        }
        BatchFieldKey::TelnetAutoLoginRetries => "0".to_string(),
        BatchFieldKey::BaudRate => "115200".to_string(),
        BatchFieldKey::DataBits => "8".to_string(),
        BatchFieldKey::Parity => "none".to_string(),
        BatchFieldKey::StopBits => "1".to_string(),
        BatchFieldKey::FlowControl => "none".to_string(),
        BatchFieldKey::AdbDirectory => riftterm_core::models::android::default_android_directory(),
        BatchFieldKey::AdbScreenQuality => "balanced".to_string(),
        BatchFieldKey::AdbScreenMaxSize => "1280".to_string(),
        BatchFieldKey::AdbScreenFps => "30".to_string(),
        BatchFieldKey::AdbScreenBitRate => "8000000".to_string(),
        BatchFieldKey::AdbScreenOrientation => "0".to_string(),
        BatchFieldKey::FtpPassiveMode => "auto".to_string(),
        BatchFieldKey::FtpFilenameEncodingMode => "auto".to_string(),
        BatchFieldKey::FtpSecurityMode => "none".to_string(),
        BatchFieldKey::FtpTlsVersion => "auto".to_string(),
        BatchFieldKey::FtpConnectTimeout => "15000".to_string(),
        _ if field.is_bool() => "false".to_string(),
        _ => return None,
    };
    Some(value)
}
