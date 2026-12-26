use riftterm_transport::connection_attempt::ConnectionAttempt;

use super::connection_kind_supports_test;
use super::credentials::{ftp_login_from_draft, telnet_config_from_draft};
use super::errors::{self, ConnectionTestError};
use crate::models::{ConnectionEditorPasswordSource, ConnectionKindTab, ConnectionPasswordEdit};

mod ftp_credentials;

#[test]
fn only_kinds_with_a_network_or_device_target_offer_a_test() {
    for kind in [
        ConnectionKindTab::Ssh,
        ConnectionKindTab::Telnet,
        ConnectionKindTab::Serial,
        ConnectionKindTab::Ftp,
        ConnectionKindTab::Adb,
    ] {
        assert!(connection_kind_supports_test(kind), "{kind:?}");
    }
    assert!(!connection_kind_supports_test(ConnectionKindTab::Local));
    // Remote-desktop tabs no longer offer a connection test.
    assert!(!connection_kind_supports_test(ConnectionKindTab::Rdp));
    assert!(!connection_kind_supports_test(ConnectionKindTab::Vnc));
    assert!(!connection_kind_supports_test(ConnectionKindTab::Spice));
}

#[test]
fn transport_failures_use_localized_categories() {
    assert_eq!(
        errors::classify_ssh_failure("Permission denied (publickey)"),
        rust_i18n::t!("dialog.testConnectionSshAuthenticationFailed")
            .to_string()
            .into()
    );
    assert_eq!(
        errors::classify_ssh_failure("Host key verification failed"),
        rust_i18n::t!("dialog.testConnectionHostKeyRejected")
            .to_string()
            .into()
    );
    assert_eq!(
        errors::classify_telnet_failure("Telnet auto-login did not complete"),
        rust_i18n::t!("dialog.testConnectionTelnetAuthenticationFailed")
            .to_string()
            .into()
    );
    assert_eq!(
        errors::transport_failure_text("Connection refused"),
        Some(
            rust_i18n::t!("dialog.testConnectionConnectionRefused")
                .to_string()
                .into()
        )
    );
    assert_eq!(
        errors::transport_failure_text("operation timed out"),
        Some(errors::test_timeout_error())
    );
    assert_eq!(errors::transport_failure_text("unexpected eof"), None);
}

#[test]
fn cancelled_and_timed_out_backends_have_distinct_results() {
    use riftterm_android::error::AdbError;
    use riftterm_files::ftp::FtpError;

    assert_eq!(
        errors::adb_test_error(&AdbError::Cancelled),
        ConnectionTestError::Cancelled
    );
    assert_eq!(
        errors::adb_test_error(&AdbError::Timeout),
        errors::test_timeout_error()
    );
    assert_eq!(
        errors::ftp_test_error(&FtpError::Cancelled),
        ConnectionTestError::Cancelled
    );
    assert_eq!(
        errors::ftp_test_error(&FtpError::Timeout),
        errors::test_timeout_error()
    );
    assert_eq!(
        errors::adb_test_error(&AdbError::Unauthorized),
        rust_i18n::t!("android.errors.unauthorized")
            .to_string()
            .into()
    );
    assert_eq!(
        errors::ftp_test_error(&FtpError::AuthenticationFailed),
        rust_i18n::t!("ftpErrors.authentication").to_string().into()
    );
    // A server without anonymous access must say so instead of reporting a
    // wrong password, which sent users looking for credentials they never had.
    assert_eq!(
        errors::ftp_test_error(&FtpError::AnonymousLoginRejected),
        rust_i18n::t!("ftpErrors.anonymousDisabled")
            .to_string()
            .into()
    );
}

#[test]
fn adb_test_reports_missing_platform_tools_locally() {
    use riftterm_android::error::AdbError;

    assert_eq!(
        errors::adb_test_error(&AdbError::ExecutableMissing),
        rust_i18n::t!("android.errors.executableMissing")
            .to_string()
            .into()
    );
}

#[test]
fn telnet_test_uses_the_draft_auto_login_credentials() {
    use crate::features::connections::connection_runtime::helpers::build_saved_connection_from_editor;
    use crate::features::test_support::app_with_visible_local_session;
    use crate::test_support::{TestAppCleanup, TestConfigDir};

    let config_dir = TestConfigDir::new("riftterm-connection-test-telnet-draft");
    let mut cx = gpui::TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, config_dir.path(), "local");
    app.update(&mut cx, |app, cx| {
        let mut editor = app.new_preferred_connection_editor_state(None, false, cx);
        editor.kind = ConnectionKindTab::Telnet;
        editor.host = "telnet.example.test".into();
        editor.port = "23".into();
        editor.username = "telnet-user".into();
        editor.auth_mode = "password".into();
        editor.password_source = ConnectionEditorPasswordSource::Direct;
        editor.password_edit = ConnectionPasswordEdit::Replace;
        editor.password = "telnet-secret".into();

        let built = build_saved_connection_from_editor(&editor).expect("draft builds");
        let mut context = app.ssh_session_config_build_context();
        context.attempt = ConnectionAttempt::default();
        let config = telnet_config_from_draft(&built, &context).expect("draft Telnet");
        assert_eq!(config.host, "telnet.example.test");
        assert_eq!(config.port, 23);
        assert_eq!(config.username, "telnet-user");
        assert_eq!(
            config.password.as_ref().map(|value| value.expose_secret()),
            Some("telnet-secret")
        );
        assert!(config.auto_login.enabled);
    });
}

#[test]
fn ftp_test_uses_the_draft_password_instead_of_skipping_authentication() {
    use riftterm_files::ftp::FtpLogin;

    use crate::features::connections::connection_runtime::helpers::build_saved_connection_from_editor;
    use crate::features::test_support::app_with_visible_local_session;
    use crate::test_support::{TestAppCleanup, TestConfigDir};

    let config_dir = TestConfigDir::new("riftterm-connection-test-ftp-draft");
    let mut cx = gpui::TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, config_dir.path(), "local");
    app.update(&mut cx, |app, cx| {
        let mut editor = app.new_preferred_connection_editor_state(None, false, cx);
        editor.kind = ConnectionKindTab::Ftp;
        editor.host = "ftp.example.test".into();
        editor.port = "21".into();
        editor.username = "ftp-user".into();
        editor.auth_mode = "password".into();
        editor.password_source = ConnectionEditorPasswordSource::Direct;
        editor.password_edit = ConnectionPasswordEdit::Replace;
        editor.password = "ftp-secret".into();

        let built = build_saved_connection_from_editor(&editor).expect("draft builds");
        let context = app.ssh_session_config_build_context();
        let login = ftp_login_from_draft(&built, "ftp-user", &context).expect("draft FTP login");
        assert_eq!(login.username(), "ftp-user");
        let FtpLogin::Password { password, .. } = login else {
            panic!("a password draft must not become an anonymous login");
        };
        assert_eq!(password.expose_secret(), "ftp-secret");
    });
}

#[test]
fn ftp_test_attempts_an_empty_password_instead_of_requiring_one() {
    use riftterm_files::ftp::FtpLogin;

    use crate::features::connections::connection_runtime::helpers::build_saved_connection_from_editor;
    use crate::features::test_support::app_with_visible_local_session;
    use crate::test_support::{TestAppCleanup, TestConfigDir};

    let config_dir = TestConfigDir::new("riftterm-connection-test-ftp-empty-password");
    let mut cx = gpui::TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, config_dir.path(), "local");
    app.update(&mut cx, |app, cx| {
        let mut editor = app.new_preferred_connection_editor_state(None, false, cx);
        editor.kind = ConnectionKindTab::Ftp;
        editor.host = "ftp.example.test".into();
        editor.port = "21".into();
        editor.username = "ftp-user".into();
        editor.auth_mode = "password".into();
        editor.password_source = ConnectionEditorPasswordSource::Direct;
        editor.password_edit = ConnectionPasswordEdit::Replace;
        editor.password = Default::default();

        let built = build_saved_connection_from_editor(&editor).expect("draft builds");
        let context = app.ssh_session_config_build_context();
        let login = ftp_login_from_draft(&built, "ftp-user", &context)
            .expect("an empty password is allowed");
        let FtpLogin::Password { username, password } = login else {
            panic!("an empty password draft must stay in password mode");
        };
        assert_eq!(username, "ftp-user");
        assert!(password.expose_secret().is_empty());
    });
}

#[test]
fn ftp_test_preserves_whitespace_only_passwords() {
    use riftterm_files::ftp::FtpLogin;

    use crate::features::connections::connection_runtime::helpers::build_saved_connection_from_editor;
    use crate::features::test_support::app_with_visible_local_session;
    use crate::test_support::{TestAppCleanup, TestConfigDir};

    let config_dir = TestConfigDir::new("riftterm-connection-test-ftp-whitespace-password");
    let mut cx = gpui::TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, config_dir.path(), "local");
    app.update(&mut cx, |app, cx| {
        let mut editor = app.new_preferred_connection_editor_state(None, false, cx);
        editor.kind = ConnectionKindTab::Ftp;
        editor.host = "ftp.example.test".into();
        editor.port = "21".into();
        editor.username = "ftp-user".into();
        editor.auth_mode = "password".into();
        editor.password_source = ConnectionEditorPasswordSource::Direct;
        editor.password_edit = ConnectionPasswordEdit::Replace;
        editor.password = "   ".into();

        let built = build_saved_connection_from_editor(&editor).expect("draft builds");
        let context = app.ssh_session_config_build_context();
        let login = ftp_login_from_draft(&built, "ftp-user", &context)
            .expect("whitespace is part of the secret");
        let FtpLogin::Password { password, .. } = login else {
            panic!("a whitespace-only password must stay in password mode");
        };
        assert_eq!(password.expose_secret(), "   ");
    });
}

#[test]
fn ftp_test_keeps_locked_password_errors() {
    use crate::features::connections::connection_runtime::helpers::build_saved_connection_from_editor;
    use crate::features::test_support::app_with_visible_local_session;
    use crate::test_support::{TestAppCleanup, TestConfigDir};

    let config_dir = TestConfigDir::new("riftterm-connection-test-ftp-locked-password");
    let mut cx = gpui::TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, config_dir.path(), "local");
    app.update(&mut cx, |app, cx| {
        let mut editor = app.new_preferred_connection_editor_state(None, false, cx);
        editor.kind = ConnectionKindTab::Ftp;
        editor.host = "ftp.example.test".into();
        editor.port = "21".into();
        editor.username = "ftp-user".into();
        editor.auth_mode = "password".into();
        editor.password_source = ConnectionEditorPasswordSource::Direct;
        editor.password_edit = ConnectionPasswordEdit::Replace;
        editor.password = "ftp-secret".into();

        let mut built = build_saved_connection_from_editor(&editor).expect("draft builds");
        let auth = built.auth.as_mut().expect("FTP draft has auth");
        auth.password = None;
        auth.password_id = None;
        auth.account_id = None;
        auth.has_password = true;

        let context = app.ssh_session_config_build_context();
        let error = ftp_login_from_draft(&built, "ftp-user", &context)
            .expect_err("a locked saved password must not fall back to an empty password");
        assert_eq!(
            error,
            rust_i18n::t!("passwordManager.lockedConnectionPassword").to_string()
        );
    });
}

#[test]
fn ssh_test_builds_from_the_unsaved_draft_instead_of_the_saved_connection() {
    use crate::features::connections::connection_runtime::helpers::build_saved_connection_from_editor;
    use crate::features::test_support::app_with_visible_local_session;
    use crate::test_support::{TestAppCleanup, TestConfigDir};

    let config_dir = TestConfigDir::new("riftterm-connection-test-ssh-draft");
    let mut cx = gpui::TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, config_dir.path(), "local");
    app.update(&mut cx, |app, cx| {
        let mut editor = app.new_preferred_connection_editor_state(None, false, cx);
        editor.kind = ConnectionKindTab::Ssh;
        editor.host = "draft.example.test".into();
        editor.port = "2222".into();
        editor.username = "draft-user".into();
        editor.auth_mode = "password".into();
        editor.password_source = ConnectionEditorPasswordSource::Direct;
        editor.password_edit = ConnectionPasswordEdit::Replace;
        editor.password = "draft-secret".into();

        let mut built = build_saved_connection_from_editor(&editor).expect("draft builds");
        built.id = riftterm_core::uuid();
        let mut context = app.ssh_session_config_build_context();
        context.attempt = ConnectionAttempt::default();
        let config = context.build_config(&built).expect("draft SSH config");
        assert_eq!(config.host, "draft.example.test");
        assert_eq!(config.port, 2222);
        assert_eq!(config.username, "draft-user");
        assert_eq!(
            config.password.as_ref().map(|value| value.expose_secret()),
            Some("draft-secret"),
            "the unsaved password must reach the probe"
        );
    });
}

#[test]
fn ssh_test_uses_the_selected_private_key() {
    use riftterm_store::StoreDomain;

    use crate::features::connections::connection_runtime::helpers::build_saved_connection_from_editor;
    use crate::features::test_support::app_with_visible_local_session;
    use crate::test_support::{TestAppCleanup, TestConfigDir};

    let config_dir = TestConfigDir::new("riftterm-connection-test-ssh-key");
    let mut cx = gpui::TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, config_dir.path(), "local");
    app.update(&mut cx, |app, cx| {
        let key_id = app
            .store_blocking_client()
            .request_mutation_fn(StoreDomain::Security, |store| {
                store.save_ssh_key(riftterm_core::models::credentials::SshKey {
                    id: String::new(),
                    sort_order: 0,
                    name: "draft key".into(),
                    key: Some("fixture-key-data".into()),
                    cert: None,
                    passphrase: None,
                    key_file_path: None,
                    cert_file_path: None,
                    has_key_data: true,
                    has_cert_data: false,
                })
            })
            .expect("save key");
        let mut editor = app.new_preferred_connection_editor_state(None, false, cx);
        editor.kind = ConnectionKindTab::Ssh;
        editor.host = "key.example.test".into();
        editor.port = "22".into();
        editor.username = "demo".into();
        editor.auth_mode = "key".into();
        editor.key_id = Some(key_id);

        let mut built = build_saved_connection_from_editor(&editor).expect("draft builds");
        built.id = riftterm_core::uuid();
        let context = app.ssh_session_config_build_context();
        let config = context.build_config(&built).expect("key auth config");
        assert!(
            config.key_auth.is_some(),
            "the selected private key must reach the probe"
        );
        assert!(!config.agent_auth);
    });
}

#[test]
fn ssh_test_uses_the_selected_agent() {
    use crate::features::connections::connection_runtime::helpers::build_saved_connection_from_editor;
    use crate::features::test_support::app_with_visible_local_session;
    use crate::test_support::{TestAppCleanup, TestConfigDir};

    let config_dir = TestConfigDir::new("riftterm-connection-test-ssh-agent");
    let mut cx = gpui::TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, config_dir.path(), "local");
    app.update(&mut cx, |app, cx| {
        let mut editor = app.new_preferred_connection_editor_state(None, false, cx);
        editor.kind = ConnectionKindTab::Ssh;
        editor.host = "agent.example.test".into();
        editor.port = "22".into();
        editor.username = "demo".into();
        editor.auth_mode = "agent".into();
        // Agent endpoints are platform-scoped; use a non-default endpoint
        // that this target can actually resolve.
        let (selected, expected) = if cfg!(windows) {
            (
                riftterm_core::SshAgentEndpoint::WindowsOpenSsh,
                riftterm_transport::SshAgentEndpoint::WindowsOpenSsh,
            )
        } else {
            (
                riftterm_core::SshAgentEndpoint::Environment {
                    variable: "RIFTTERM_TEST_AGENT".into(),
                },
                riftterm_transport::SshAgentEndpoint::Environment {
                    variable: "RIFTTERM_TEST_AGENT".into(),
                },
            )
        };
        editor.agent_endpoint = selected;

        let mut built = build_saved_connection_from_editor(&editor).expect("draft builds");
        built.id = riftterm_core::uuid();
        let context = app.ssh_session_config_build_context();
        let config = context.build_config(&built).expect("agent auth config");
        assert!(config.agent_auth, "agent auth must reach the probe");
        assert!(config.key_auth.is_none());
        assert_eq!(config.agent_endpoint, expected);
    });
}

#[test]
fn removed_connection_type_test_reports_the_localized_unsupported_error() {
    riftterm_i18n::preload().expect("catalog");
    use crate::features::test_support::app_with_visible_local_session;
    use crate::test_support::{TestAppCleanup, TestConfigDir};

    let config_dir = TestConfigDir::new("riftterm-connection-test-removed-type");
    let mut cx = gpui::TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, config_dir.path(), "local");
    app.update(&mut cx, |app, _cx| {
        let removed = [
            serde_json::json!({
                "id": "browser",
                "name": "Browser",
                "type": "browser",
                "url": "https://console.example.test"
            }),
            serde_json::json!({
                "id": "rdp",
                "name": "Windows host",
                "type": "rdp",
                "host": "192.168.1.20"
            }),
            serde_json::json!({
                "id": "vnc",
                "name": "Remote X",
                "type": "vnc",
                "host": "192.168.1.30"
            }),
            serde_json::json!({
                "id": "spice",
                "name": "Virtualized host",
                "type": "spice",
                "endpoint": {"host": "spice.example.test"}
            }),
        ];
        let context = app.ssh_session_config_build_context();
        for fixture in removed {
            let connection: riftterm_core::SavedConnection =
                serde_json::from_value(fixture).unwrap();
            let result = super::runtime::run_connection_test(
                &connection,
                &context,
                ConnectionAttempt::default(),
                None,
            );
            let error = match result {
                Err(error) => error,
                Ok(_) => panic!("a removed connection type has no connection test to run"),
            };
            assert_eq!(
                error.message(),
                rust_i18n::t!("dialog.connectionTypeNoLongerSupported").to_string()
            );
        }
    });
}
