use crate::models::ConnectionEditorSection;
/// What the selected connections currently hold for one field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldBasis {
    /// No selected connection supports this field (Local/Serial, non-SSH, ...).
    #[default]
    Inapplicable,
    /// Selected connections differ; Keep preserves each original value.
    Mixed,
    /// Selected connections agree; the draft holds that value.
    Uniform,
}

/// Every field the batch editor exposes. Keys double as widget id suffixes.
///
/// The first block is editable and participates in the write patch. The second
/// block mirrors fields that exist in the connection editor but must stay
/// disabled here: they are rendered in place, never patched, and never receive
/// a widget id that could be focused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BatchFieldKey {
    EtServerPath,
    MoshServerPath,
    EtTcpHost,
    MoshUdpHost,
    EtTcpPort,
    MoshPortStart,
    MoshPortEnd,
    MoshPrediction,

    Group,
    Description,
    Icon,
    IconAutoDetect,
    Port,
    Username,
    Encoding,
    Backspace,
    SshProfile,
    TerminalType,
    SshCompatibility,
    DynamicTabTitle,
    SftpEnabled,
    SftpCompatibility,
    SftpCwdFollow,
    SftpShellTimeout,
    SftpFilenameEncoding,
    SftpPipelineDepth,
    AgentForwarding,
    PostLoginEnabled,
    PostLoginInterpretEscapes,
    PostLoginCommand,
    PostLoginDelay,
    SshAlgorithmMode,
    SshKex,
    SshCiphers,
    SshMacs,
    SshHostKeys,
    AllowShortRsaHostKeys,

    AdbDirectory,
    AdbScreenQuality,
    AdbScreenMaxSize,
    AdbScreenFps,
    AdbScreenBitRate,
    AdbScreenPowerOn,
    AdbScreenOrientation,
    FtpInitialDirectory,
    FtpLocalInitialDirectory,
    FtpPassiveMode,
    FtpFilenameEncodingMode,
    FtpFilenameEncoding,
    FtpAsciiMode,
    FtpSecurityMode,
    FtpTlsVersion,
    FtpConnectTimeout,

    Name,
    Host,
    AdbSerial,
    Tags,
    Account,
    Password,
    AuthMode,
    Otp,
    OtpAutoFill,
    Key,
    SshAuthAgentEndpoint,
    SshAuthAgentEnvironment,
    SshAuthAgentSocket,
    Proxy,
    ProxyJump,
    ShellPath,
    ShellArgs,
    WorkingDir,
    SerialPort,
    BaudRate,
    DataBits,
    Parity,
    StopBits,
    FlowControl,
    TelnetRawTcp,
    TelnetKeepAlive,
    TelnetLocalEcho,
    TelnetLocalLineEdit,
    TelnetForceChar,
    TelnetSendNaws,
    TelnetSendSga,
    TelnetEnterMode,
    TelnetAutoLoginEnabled,
    TelnetAutoLoginWake,
    TelnetAutoLoginTimeout,
    TelnetAutoLoginRetries,
    TelnetAutoLoginUserPrompt,
    TelnetAutoLoginPasswordPrompt,
    TelnetAutoLoginSuccessPrompt,
    TelnetAutoLoginFailurePrompt,
    RecordingUseGlobal,
    RecordingAutoStart,
    RecordingMode,
    AgentExternal,
    AgentStoredKeys,
    AgentPolicy,
    AgentEndpoints,
}

impl BatchFieldKey {
    pub fn key(self) -> &'static str {
        match self {
            Self::EtServerPath => "et-server_path",
            Self::MoshServerPath => "mosh-server_path",
            Self::EtTcpHost => "et-tcp_host",
            Self::MoshUdpHost => "mosh-udp_host",
            Self::EtTcpPort => "et-tcp_port",
            Self::MoshPortStart => "mosh-udp_port_start",
            Self::MoshPortEnd => "mosh-udp_port_end",
            Self::MoshPrediction => "mosh-prediction",

            Self::Group => "group",
            Self::Description => "description",
            Self::Icon => "icon",
            Self::IconAutoDetect => "icon-auto-detect",
            Self::Port => "port",
            Self::Username => "username",
            Self::Encoding => "encoding",
            Self::Backspace => "backspace",
            Self::SshProfile => "ssh-profile",
            Self::TerminalType => "terminal-type",
            Self::SshCompatibility => "ssh-compatibility",
            Self::DynamicTabTitle => "dynamic-tab-title",
            Self::SftpEnabled => "sftp-enabled",
            Self::SftpCompatibility => "sftp-compatibility",
            Self::SftpCwdFollow => "sftp-cwd-follow",
            Self::SftpShellTimeout => "sftp-shell-timeout",
            Self::SftpFilenameEncoding => "sftp-filename-encoding",
            Self::SftpPipelineDepth => "sftp-pipeline-depth",
            Self::AgentForwarding => "agent-forwarding",
            Self::PostLoginEnabled => "post-login-enabled",
            Self::PostLoginInterpretEscapes => "post-login-interpret-escapes",
            Self::PostLoginCommand => "post-login-command",
            Self::PostLoginDelay => "post-login-delay",
            Self::SshAlgorithmMode => "ssh-algorithm-mode",
            Self::SshKex => "ssh-kex",
            Self::SshCiphers => "ssh-ciphers",
            Self::SshMacs => "ssh-macs",
            Self::SshHostKeys => "ssh-host-keys",
            Self::AllowShortRsaHostKeys => "allow-short-rsa-host-keys",
            Self::AdbDirectory => "adb-directory",
            Self::AdbScreenQuality => "adb-screen-quality",
            Self::AdbScreenMaxSize => "adb-screen-max-size",
            Self::AdbScreenFps => "adb-screen-max-fps",
            Self::AdbScreenBitRate => "adb-screen-bit-rate",
            Self::AdbScreenPowerOn => "adb-screen-power-on",
            Self::AdbScreenOrientation => "adb-screen-orientation",
            Self::FtpInitialDirectory => "ftp-initial-directory",
            Self::FtpLocalInitialDirectory => "ftp-local-initial-directory",
            Self::FtpPassiveMode => "ftp-passive-mode",
            Self::FtpFilenameEncodingMode => "ftp-filename-encoding-mode",
            Self::FtpFilenameEncoding => "ftp-filename-encoding",
            Self::FtpAsciiMode => "ftp-ascii-mode",
            Self::FtpSecurityMode => "ftp-security-mode",
            Self::FtpTlsVersion => "ftp-tls-version",
            Self::FtpConnectTimeout => "ftp-connect-timeout",
            Self::Name => "display.name",
            Self::Host => "display.host",
            Self::AdbSerial => "display.adb-serial",
            Self::Tags => "display.tags",
            Self::Account => "display.account",
            Self::Password => "display.password",
            Self::AuthMode => "display.auth-mode",
            Self::Otp => "display.otp",
            Self::OtpAutoFill => "display.otp-auto-fill",
            Self::Key => "display.key",
            Self::SshAuthAgentEndpoint => "display.ssh-auth-agent-endpoint",
            Self::SshAuthAgentEnvironment => "display.ssh-auth-agent-environment",
            Self::SshAuthAgentSocket => "display.ssh-auth-agent-socket",
            Self::Proxy => "display.proxy",
            Self::ProxyJump => "display.proxy-jump",
            Self::ShellPath => "display.shell-path",
            Self::ShellArgs => "display.shell-args",
            Self::WorkingDir => "display.working-dir",
            Self::SerialPort => "display.serial-port",
            Self::BaudRate => "display.baud-rate",
            Self::DataBits => "display.data-bits",
            Self::Parity => "display.parity",
            Self::StopBits => "display.stop-bits",
            Self::FlowControl => "display.flow-control",
            Self::TelnetRawTcp => "display.telnet-raw-tcp",
            Self::TelnetKeepAlive => "display.telnet-keep-alive",
            Self::TelnetLocalEcho => "display.telnet-local-echo",
            Self::TelnetLocalLineEdit => "display.telnet-local-line-edit",
            Self::TelnetForceChar => "display.telnet-force-char",
            Self::TelnetSendNaws => "display.telnet-send-naws",
            Self::TelnetSendSga => "display.telnet-send-sga",
            Self::TelnetEnterMode => "display.telnet-enter-mode",
            Self::TelnetAutoLoginEnabled => "display.telnet-auto-login-enabled",
            Self::TelnetAutoLoginWake => "display.telnet-auto-login-wake",
            Self::TelnetAutoLoginTimeout => "display.telnet-auto-login-timeout",
            Self::TelnetAutoLoginRetries => "display.telnet-auto-login-retries",
            Self::TelnetAutoLoginUserPrompt => "display.telnet-auto-login-user-prompt",
            Self::TelnetAutoLoginPasswordPrompt => "display.telnet-auto-login-password-prompt",
            Self::TelnetAutoLoginSuccessPrompt => "display.telnet-auto-login-success-prompt",
            Self::TelnetAutoLoginFailurePrompt => "display.telnet-auto-login-failure-prompt",
            Self::RecordingUseGlobal => "display.recording-use-global",
            Self::RecordingAutoStart => "display.recording-auto-start",
            Self::RecordingMode => "display.recording-mode",
            Self::AgentExternal => "display.agent-external",
            Self::AgentStoredKeys => "display.agent-stored-keys",
            Self::AgentPolicy => "display.agent-policy",
            Self::AgentEndpoints => "display.agent-endpoints",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        EDITABLE_FIELDS
            .iter()
            .copied()
            .find(|field| field.key() == key)
    }

    /// Fields the batch editor can write. Everything else in the enum is
    /// rendered for position parity with the connection editor and is always
    /// disabled, so it must never produce a widget id or a patch.
    pub fn is_editable(self) -> bool {
        EDITABLE_FIELDS.contains(&self)
    }

    pub fn label_key(self) -> &'static str {
        match self {
            Self::EtServerPath => "et.serverPath",
            Self::MoshServerPath => "mosh.serverPath",
            Self::EtTcpHost => "et.tcpHost",
            Self::MoshUdpHost => "mosh.udpHost",
            Self::EtTcpPort => "et.tcpPort",
            Self::MoshPortStart => "mosh.portStart",
            Self::MoshPortEnd => "mosh.portEnd",
            Self::MoshPrediction => "mosh.prediction",

            Self::Group => "dialog.group",
            Self::Description => "dialog.description",
            Self::Icon => "dialog.icon",
            Self::IconAutoDetect => "dialog.iconAutoDetect",
            Self::Port => "dialog.port",
            Self::Username => "dialog.username",
            Self::Encoding => "connection.encoding",
            Self::Backspace => "dialog.backspaceMode",
            Self::SshProfile => "dialog.sshProfile",
            Self::TerminalType => "dialog.sshTerminalType",
            Self::SshCompatibility => "dialog.sshCompatibilityMode",
            Self::DynamicTabTitle => "dialog.dynamicTabTitle",
            Self::SftpEnabled => "dialog.enabled",
            Self::SftpCompatibility => "dialog.sftpCompatibilityMode",
            Self::SftpCwdFollow => "dialog.sftpCwdFollowMode",
            Self::SftpShellTimeout => "dialog.sftpShellDetectionTimeout",
            Self::SftpFilenameEncoding => "dialog.sftpFilenameEncoding",
            Self::SftpPipelineDepth => "dialog.sftpPipelineDepth",
            Self::AgentForwarding => "dialog.sshAgentForwarding",
            Self::PostLoginEnabled => "dialog.enabled",
            Self::PostLoginInterpretEscapes => "dialog.interpretEscapes",
            Self::PostLoginCommand => "dialog.postLoginCommandContent",
            Self::PostLoginDelay => "dialog.postLoginDelay",
            Self::SshAlgorithmMode => "dialog.algorithmMode",
            Self::SshKex => "dialog.algorithmKexTab",
            Self::SshCiphers => "dialog.algorithmCiphersTab",
            Self::SshMacs => "dialog.algorithmMacsTab",
            Self::SshHostKeys => "dialog.algorithmHostKeysTab",
            Self::AllowShortRsaHostKeys => "dialog.allowShortRsaHostKeys",
            Self::AdbDirectory => "android.directory",
            Self::AdbScreenQuality => "android.qualityPreset",
            Self::AdbScreenMaxSize => "android.maxSize",
            Self::AdbScreenFps => "android.maxFps",
            Self::AdbScreenBitRate => "android.bitRate",
            Self::AdbScreenPowerOn => "android.powerOn",
            Self::AdbScreenOrientation => "android.orientation",
            Self::FtpInitialDirectory => "dialog.ftpInitialDirectory",
            Self::FtpLocalInitialDirectory => "dialog.ftpLocalInitialDirectory",
            Self::FtpPassiveMode => "dialog.ftpPassiveMode",
            Self::FtpFilenameEncodingMode => "dialog.filenameEncodingTitle",
            Self::FtpFilenameEncoding => "dialog.filenameEncodingLabel",
            Self::FtpAsciiMode => "dialog.ftpAsciiMode",
            Self::FtpSecurityMode => "dialog.ftpSecurityMode",
            Self::FtpTlsVersion => "dialog.ftpTlsVersion",
            Self::FtpConnectTimeout => "dialog.ftpConnectTimeout",
            Self::Name => "dialog.connectionName",
            Self::Host => "dialog.host",
            Self::AdbSerial => "android.deviceSerial",
            Self::Tags => "dialog.tags",
            Self::Account => "dialog.account",
            Self::Password => "dialog.password",
            Self::AuthMode => "dialog.authentication",
            Self::Otp => "dialog.selectOtp",
            Self::OtpAutoFill => "dialog.autoFillOtp",
            Self::Key => "dialog.privateKey",
            Self::SshAuthAgentEndpoint => "dialog.sshAgentEndpoint",
            Self::SshAuthAgentEnvironment => "dialog.sshAgentEnvironmentVariable",
            Self::SshAuthAgentSocket => "dialog.sshAgentSocketPath",
            Self::Proxy => "dialog.proxySelect",
            Self::ProxyJump => "dialog.selectProxyJump",
            Self::ShellPath => "dialog.shellPath",
            Self::ShellArgs => "dialog.shellArgs",
            Self::WorkingDir => "dialog.workingDir",
            Self::SerialPort => "dialog.serialPort",
            Self::BaudRate => "dialog.baudRate",
            Self::DataBits => "dialog.dataBits",
            Self::Parity => "dialog.parity",
            Self::StopBits => "dialog.stopBits",
            Self::FlowControl => "dialog.serialFlowControl",
            Self::TelnetRawTcp => "dialog.telnetRawTcpCli",
            Self::TelnetKeepAlive => "dialog.telnetKeepAliveInterval",
            Self::TelnetLocalEcho => "dialog.telnetLocalEcho",
            Self::TelnetLocalLineEdit => "dialog.telnetLocalLineEdit",
            Self::TelnetForceChar => "dialog.telnetForceCharAtATime",
            Self::TelnetSendNaws => "dialog.telnetSendNaws",
            Self::TelnetSendSga => "dialog.telnetSendSga",
            Self::TelnetEnterMode => "dialog.telnetEnterMode",
            Self::TelnetAutoLoginEnabled => "dialog.enabled",
            Self::TelnetAutoLoginWake => "dialog.telnetAutoLoginWakeEnter",
            Self::TelnetAutoLoginTimeout => "dialog.telnetAutoLoginTimeout",
            Self::TelnetAutoLoginRetries => "dialog.telnetAutoLoginMaxRetries",
            Self::TelnetAutoLoginUserPrompt => "dialog.telnetAutoLoginUsernamePrompt",
            Self::TelnetAutoLoginPasswordPrompt => "dialog.telnetAutoLoginPasswordPrompt",
            Self::TelnetAutoLoginSuccessPrompt => "dialog.telnetAutoLoginSuccessPrompt",
            Self::TelnetAutoLoginFailurePrompt => "dialog.telnetAutoLoginFailurePrompt",
            Self::RecordingUseGlobal => "dialog.recordingUseGlobal",
            Self::RecordingAutoStart => "dialog.recordingAutoStart",
            Self::RecordingMode => "dialog.recordingMode",
            Self::AgentExternal => "dialog.sshAgentExternalSource",
            Self::AgentStoredKeys => "dialog.sshAgentStoredKeysSource",
            Self::AgentPolicy => "dialog.sshAgentForwardingPolicy",
            Self::AgentEndpoints => "dialog.sshAgentEndpointList",
        }
    }

    pub fn is_bool(self) -> bool {
        matches!(
            self,
            Self::IconAutoDetect
                | Self::DynamicTabTitle
                | Self::SshCompatibility
                | Self::AllowShortRsaHostKeys
                | Self::SftpEnabled
                | Self::SftpCompatibility
                | Self::AgentForwarding
                | Self::PostLoginEnabled
                | Self::PostLoginInterpretEscapes
                | Self::OtpAutoFill
                | Self::TelnetRawTcp
                | Self::TelnetLocalEcho
                | Self::TelnetLocalLineEdit
                | Self::TelnetForceChar
                | Self::TelnetSendNaws
                | Self::TelnetSendSga
                | Self::TelnetAutoLoginEnabled
                | Self::TelnetAutoLoginWake
                | Self::RecordingUseGlobal
                | Self::RecordingAutoStart
                | Self::AgentExternal
                | Self::AgentStoredKeys
                | Self::AdbScreenPowerOn
                | Self::FtpAsciiMode
        )
    }
}

/// Fields the batch editor writes. Each one keeps its connection-editor
/// position; the connection editor labels stay in place for the rest.
pub const EDITABLE_FIELDS: [BatchFieldKey; 96] = [
    BatchFieldKey::EtServerPath,
    BatchFieldKey::MoshServerPath,
    BatchFieldKey::EtTcpHost,
    BatchFieldKey::MoshUdpHost,
    BatchFieldKey::EtTcpPort,
    BatchFieldKey::MoshPortStart,
    BatchFieldKey::MoshPortEnd,
    BatchFieldKey::MoshPrediction,
    BatchFieldKey::Group,
    BatchFieldKey::Description,
    BatchFieldKey::Icon,
    BatchFieldKey::IconAutoDetect,
    BatchFieldKey::Port,
    BatchFieldKey::Username,
    BatchFieldKey::Encoding,
    BatchFieldKey::Backspace,
    BatchFieldKey::SshProfile,
    BatchFieldKey::TerminalType,
    BatchFieldKey::SshCompatibility,
    BatchFieldKey::DynamicTabTitle,
    BatchFieldKey::SftpEnabled,
    BatchFieldKey::SftpCompatibility,
    BatchFieldKey::SftpCwdFollow,
    BatchFieldKey::SftpShellTimeout,
    BatchFieldKey::SftpFilenameEncoding,
    BatchFieldKey::SftpPipelineDepth,
    BatchFieldKey::AgentForwarding,
    BatchFieldKey::PostLoginEnabled,
    BatchFieldKey::PostLoginInterpretEscapes,
    BatchFieldKey::PostLoginCommand,
    BatchFieldKey::PostLoginDelay,
    BatchFieldKey::SshAlgorithmMode,
    BatchFieldKey::SshKex,
    BatchFieldKey::SshCiphers,
    BatchFieldKey::SshMacs,
    BatchFieldKey::SshHostKeys,
    BatchFieldKey::AllowShortRsaHostKeys,
    BatchFieldKey::Tags,
    BatchFieldKey::Account,
    BatchFieldKey::Password,
    BatchFieldKey::AuthMode,
    BatchFieldKey::Otp,
    BatchFieldKey::OtpAutoFill,
    BatchFieldKey::Key,
    BatchFieldKey::SshAuthAgentEndpoint,
    BatchFieldKey::SshAuthAgentEnvironment,
    BatchFieldKey::SshAuthAgentSocket,
    BatchFieldKey::Proxy,
    BatchFieldKey::ProxyJump,
    BatchFieldKey::ShellPath,
    BatchFieldKey::ShellArgs,
    BatchFieldKey::WorkingDir,
    BatchFieldKey::SerialPort,
    BatchFieldKey::BaudRate,
    BatchFieldKey::DataBits,
    BatchFieldKey::Parity,
    BatchFieldKey::StopBits,
    BatchFieldKey::FlowControl,
    BatchFieldKey::TelnetRawTcp,
    BatchFieldKey::TelnetKeepAlive,
    BatchFieldKey::TelnetLocalEcho,
    BatchFieldKey::TelnetLocalLineEdit,
    BatchFieldKey::TelnetForceChar,
    BatchFieldKey::TelnetSendNaws,
    BatchFieldKey::TelnetSendSga,
    BatchFieldKey::TelnetEnterMode,
    BatchFieldKey::TelnetAutoLoginEnabled,
    BatchFieldKey::TelnetAutoLoginWake,
    BatchFieldKey::TelnetAutoLoginTimeout,
    BatchFieldKey::TelnetAutoLoginRetries,
    BatchFieldKey::TelnetAutoLoginUserPrompt,
    BatchFieldKey::TelnetAutoLoginPasswordPrompt,
    BatchFieldKey::TelnetAutoLoginSuccessPrompt,
    BatchFieldKey::TelnetAutoLoginFailurePrompt,
    BatchFieldKey::RecordingUseGlobal,
    BatchFieldKey::RecordingAutoStart,
    BatchFieldKey::RecordingMode,
    BatchFieldKey::AgentExternal,
    BatchFieldKey::AgentStoredKeys,
    BatchFieldKey::AgentPolicy,
    BatchFieldKey::AdbDirectory,
    BatchFieldKey::AdbScreenQuality,
    BatchFieldKey::AdbScreenMaxSize,
    BatchFieldKey::AdbScreenFps,
    BatchFieldKey::AdbScreenBitRate,
    BatchFieldKey::AdbScreenPowerOn,
    BatchFieldKey::AdbScreenOrientation,
    BatchFieldKey::FtpInitialDirectory,
    BatchFieldKey::FtpLocalInitialDirectory,
    BatchFieldKey::FtpPassiveMode,
    BatchFieldKey::FtpFilenameEncodingMode,
    BatchFieldKey::FtpFilenameEncoding,
    BatchFieldKey::FtpAsciiMode,
    BatchFieldKey::FtpSecurityMode,
    BatchFieldKey::FtpTlsVersion,
    BatchFieldKey::FtpConnectTimeout,
];

/// Fields that exist in the connection editor but cannot be batch-written.
/// They are rendered `disabled` in their original position and never enter a
/// patch, so their value is only ever read for display.
pub const DISPLAY_FIELDS: [BatchFieldKey; 4] = [
    BatchFieldKey::Name,
    BatchFieldKey::Host,
    BatchFieldKey::AdbSerial,
    BatchFieldKey::AgentEndpoints,
];

/// The only row-level actions the batch editor offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchFieldAction {
    /// Text and list fields: deleting the content clears the value.
    None,
    /// Booleans, enums, steppers and dropdowns: writes the documented default.
    ResetDefault,
    /// The inline password row: removes the stored credential.
    ClearPassword,
}

impl BatchFieldKey {
    /// The connection-editor section the row belongs to. Exhaustive on purpose:
    /// adding a batch field must place it in a section.
    pub fn section(self) -> ConnectionEditorSection {
        match self {
            Self::Group
            | Self::Description
            | Self::Icon
            | Self::IconAutoDetect
            | Self::Name
            | Self::EtServerPath
            | Self::EtTcpHost
            | Self::EtTcpPort
            | Self::MoshServerPath
            | Self::MoshUdpHost
            | Self::MoshPortStart
            | Self::MoshPortEnd
            | Self::MoshPrediction
            | Self::Host
            | Self::Port
            | Self::Username
            | Self::AdbSerial
            | Self::Tags
            | Self::Account
            | Self::Password
            | Self::AuthMode
            | Self::Otp
            | Self::OtpAutoFill
            | Self::Key
            | Self::SshAuthAgentEndpoint
            | Self::SshAuthAgentEnvironment
            | Self::SshAuthAgentSocket
            | Self::ShellPath
            | Self::ShellArgs
            | Self::WorkingDir
            | Self::SerialPort
            | Self::BaudRate
            | Self::DataBits
            | Self::Parity
            | Self::StopBits
            | Self::FlowControl
            | Self::AdbDirectory => ConnectionEditorSection::Basic,
            Self::Proxy | Self::ProxyJump => ConnectionEditorSection::Network,
            Self::Encoding
            | Self::Backspace
            | Self::SshProfile
            | Self::TerminalType
            | Self::SshCompatibility
            | Self::DynamicTabTitle
            | Self::RecordingUseGlobal
            | Self::RecordingAutoStart
            | Self::RecordingMode => ConnectionEditorSection::Terminal,
            Self::SftpEnabled
            | Self::SftpCompatibility
            | Self::SftpCwdFollow
            | Self::SftpShellTimeout
            | Self::SftpFilenameEncoding
            | Self::SftpPipelineDepth => ConnectionEditorSection::Sftp,
            Self::AgentForwarding
            | Self::AgentExternal
            | Self::AgentStoredKeys
            | Self::AgentPolicy
            | Self::AgentEndpoints => ConnectionEditorSection::Forwarding,
            Self::PostLoginEnabled
            | Self::PostLoginInterpretEscapes
            | Self::PostLoginCommand
            | Self::PostLoginDelay => ConnectionEditorSection::PostLogin,
            Self::SshAlgorithmMode
            | Self::SshKex
            | Self::SshCiphers
            | Self::SshMacs
            | Self::SshHostKeys
            | Self::AllowShortRsaHostKeys => ConnectionEditorSection::Algorithms,
            Self::TelnetAutoLoginEnabled
            | Self::TelnetAutoLoginWake
            | Self::TelnetAutoLoginTimeout
            | Self::TelnetAutoLoginRetries
            | Self::TelnetAutoLoginUserPrompt
            | Self::TelnetAutoLoginPasswordPrompt
            | Self::TelnetAutoLoginSuccessPrompt
            | Self::TelnetAutoLoginFailurePrompt => ConnectionEditorSection::AutoLogin,
            Self::TelnetRawTcp
            | Self::TelnetKeepAlive
            | Self::TelnetLocalEcho
            | Self::TelnetLocalLineEdit
            | Self::TelnetForceChar
            | Self::TelnetSendNaws
            | Self::TelnetSendSga
            | Self::TelnetEnterMode => ConnectionEditorSection::Compatibility,
            Self::AdbScreenQuality
            | Self::AdbScreenMaxSize
            | Self::AdbScreenFps
            | Self::AdbScreenBitRate
            | Self::AdbScreenPowerOn
            | Self::AdbScreenOrientation => ConnectionEditorSection::AndroidScreen,
            Self::FtpFilenameEncodingMode | Self::FtpFilenameEncoding => {
                ConnectionEditorSection::Charset
            }
            Self::FtpPassiveMode
            | Self::FtpAsciiMode
            | Self::FtpSecurityMode
            | Self::FtpTlsVersion
            | Self::FtpInitialDirectory
            | Self::FtpLocalInitialDirectory
            | Self::FtpConnectTimeout => ConnectionEditorSection::Advanced,
        }
    }

    pub const fn action(self) -> BatchFieldAction {
        match self {
            Self::Password => BatchFieldAction::ClearPassword,
            Self::Group
            | Self::Description
            | Self::Icon
            | Self::Name
            | Self::Host
            | Self::AdbSerial
            | Self::AgentEndpoints
            | Self::Tags
            | Self::PostLoginCommand
            | Self::Account
            | Self::Otp
            | Self::Key
            | Self::SshAuthAgentEndpoint
            | Self::SshAuthAgentEnvironment
            | Self::SshAuthAgentSocket
            | Self::Proxy
            | Self::ProxyJump
            | Self::SshKex
            | Self::SshCiphers
            | Self::SshMacs
            | Self::SshHostKeys
            | Self::ShellPath
            | Self::ShellArgs
            | Self::WorkingDir
            | Self::TelnetAutoLoginUserPrompt
            | Self::TelnetAutoLoginPasswordPrompt
            | Self::TelnetAutoLoginSuccessPrompt
            | Self::TelnetAutoLoginFailurePrompt
            | Self::AdbDirectory
            | Self::FtpInitialDirectory
            | Self::FtpLocalInitialDirectory
            | Self::FtpFilenameEncoding => BatchFieldAction::None,
            _ => BatchFieldAction::ResetDefault,
        }
    }
}

pub fn batch_field_is_select(field: BatchFieldKey) -> bool {
    matches!(
        field,
        BatchFieldKey::MoshPrediction
            | BatchFieldKey::AuthMode
            | BatchFieldKey::Group
            | BatchFieldKey::Icon
            | BatchFieldKey::Encoding
            | BatchFieldKey::Backspace
            | BatchFieldKey::SshProfile
            | BatchFieldKey::TerminalType
            | BatchFieldKey::SftpCwdFollow
            | BatchFieldKey::SftpFilenameEncoding
            | BatchFieldKey::SftpPipelineDepth
            | BatchFieldKey::SshAlgorithmMode
            | BatchFieldKey::SshAuthAgentEndpoint
            | BatchFieldKey::Account
            | BatchFieldKey::Key
            | BatchFieldKey::Otp
            | BatchFieldKey::Proxy
            | BatchFieldKey::ProxyJump
            | BatchFieldKey::SerialPort
            | BatchFieldKey::BaudRate
            | BatchFieldKey::DataBits
            | BatchFieldKey::Parity
            | BatchFieldKey::StopBits
            | BatchFieldKey::FlowControl
            | BatchFieldKey::TelnetEnterMode
            | BatchFieldKey::RecordingMode
            | BatchFieldKey::AgentPolicy
            | BatchFieldKey::AdbScreenQuality
            | BatchFieldKey::AdbScreenOrientation
            | BatchFieldKey::FtpPassiveMode
            | BatchFieldKey::FtpFilenameEncodingMode
            | BatchFieldKey::FtpFilenameEncoding
            | BatchFieldKey::FtpSecurityMode
            | BatchFieldKey::FtpTlsVersion
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_batch_field_label_exists_in_all_supported_locales() {
        use super::{DISPLAY_FIELDS, EDITABLE_FIELDS};
        use rust_i18n::Backend as _;
        riftterm_i18n::preload().unwrap();
        for locale in riftterm_i18n::available_locales() {
            for field in DISPLAY_FIELDS.into_iter().chain(EDITABLE_FIELDS) {
                let key = field.label_key();
                assert!(
                    riftterm_i18n::SharedCatalogBackend
                        .translate(&locale, key)
                        .is_some(),
                    "{locale}: {key}"
                );
            }
            for (key, placeholders) in [
                ("saved", &["updated", "unchanged", "skippedFields"][..]),
                ("fieldApplicability", &["applicable", "total"][..]),
                ("skipProtocol", &["count"][..]),
                ("skipMstsc", &["count"][..]),
                ("skipNonFixed", &["count"][..]),
                ("skipGlobalRecording", &["count"][..]),
            ] {
                let value = riftterm_i18n::SharedCatalogBackend
                    .translate(&locale, &format!("assets.batch.{key}"))
                    .unwrap();
                for placeholder in placeholders {
                    assert!(
                        value.contains(&format!("%{{{placeholder}}}")),
                        "{locale}: {key}: {placeholder}"
                    );
                }
            }
        }
    }
}
