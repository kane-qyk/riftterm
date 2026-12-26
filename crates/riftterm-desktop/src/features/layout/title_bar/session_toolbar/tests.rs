use gpui::TestAppContext;

use super::policy::{SessionToolbarContext, ToolbarCapabilities};
use crate::features::layout::title_bar::definition::TitleMenuCommand;
use crate::features::test_support::{app_with_visible_ssh_session, session_focus_test_window};
use crate::models::HeaderStatusMode;
use crate::test_support::{TestAppCleanup, TestConfigDir};

fn context(capabilities: ToolbarCapabilities, mode: HeaderStatusMode) -> SessionToolbarContext {
    SessionToolbarContext {
        session_id: Some("pane".into()),
        capabilities,
        preferred_mode: mode,
        visible: true,
    }
}

#[test]
fn temporary_host_loss_keeps_choices_but_falls_back_without_changing_preference() {
    for mode in HeaderStatusMode::ALL {
        let mut context = context(
            ToolbarCapabilities {
                host: true,
                accelerators: true,
                host_available: true,
                ..Default::default()
            },
            mode,
        );
        assert_eq!(context.effective_mode(), mode);
        context.capabilities.host_available = false;
        assert!(context.supports_mode(mode));
        assert_eq!(
            context.effective_mode(),
            if mode == HeaderStatusMode::DateTime {
                mode
            } else {
                HeaderStatusMode::Session
            }
        );
        assert_eq!(context.preferred_mode, mode);
        context.capabilities.host_available = true;
        assert_eq!(context.effective_mode(), mode);
        context.visible = false;
        assert!(
            HeaderStatusMode::ALL
                .into_iter()
                .all(|mode| !context.displays(mode))
        );
    }
}

#[test]
fn unsupported_modes_are_hidden_and_accelerators_can_be_restricted_separately() {
    let mut context = context(ToolbarCapabilities::default(), HeaderStatusMode::Gpu);
    assert_eq!(
        HeaderStatusMode::ALL
            .into_iter()
            .filter(|mode| context.supports_mode(*mode))
            .collect::<Vec<_>>(),
        vec![HeaderStatusMode::Session, HeaderStatusMode::DateTime]
    );
    context.capabilities.host = true;
    context.capabilities.host_available = true;
    assert!(context.mode_enabled(HeaderStatusMode::Resources));
    assert!(context.mode_enabled(HeaderStatusMode::Host));
    assert!(!context.supports_mode(HeaderStatusMode::Gpu));
    assert!(!context.supports_mode(HeaderStatusMode::Npu));
}

#[test]
fn header_status_demand_and_preference_survive_connection_changes() {
    let root = TestConfigDir::new("riftterm-session-toolbar-switch");
    let mut cx = TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_ssh_session(&mut cx, root.path(), "ssh");
    app.update(&mut cx, |app, _| {
        app.settings.set_header_status_mode("resources".into());
        assert!(app.header_status_needs_stats());
        app.session.metadata_mut("ssh").unwrap().disconnected = true;
        assert!(!app.header_status_needs_stats());
        assert!(
            app.session_toolbar_context()
                .supports_mode(HeaderStatusMode::Resources)
        );
        app.session.metadata_mut("ssh").unwrap().disconnected = false;
        assert!(app.header_status_needs_stats());
        app.settings.set_header_status_visible(false);
        assert!(!app.header_status_needs_stats());
        app.settings.set_header_status_visible(true);
        assert!(app.header_status_needs_stats());
        assert_eq!(app.settings.summary().ui_header_status_mode, "resources");
    });
}

#[test]
fn ssh_compatibility_and_sftp_modes_remove_host_choices() {
    let root = TestConfigDir::new("riftterm-session-toolbar-ssh-capabilities");
    let mut cx = TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_ssh_session(&mut cx, root.path(), "ssh");
    app.update(&mut cx, |app, _| {
        app.settings.set_header_status_mode("gpu".into());
        assert!(app.header_status_needs_gpu());
        app.session
            .metadata_mut("ssh")
            .unwrap()
            .ssh_config
            .as_mut()
            .unwrap()
            .ssh_compatibility_mode = true;
        assert!(
            !app.session_toolbar_context()
                .supports_mode(HeaderStatusMode::Resources)
        );
        assert!(!app.header_status_needs_gpu());
        let config = app
            .session
            .metadata_mut("ssh")
            .unwrap()
            .ssh_config
            .as_mut()
            .unwrap();
        config.ssh_compatibility_mode = false;
        config.runtime_mode = riftterm_core::models::ssh_runtime::SshRuntimeMode::Sftp;
        assert!(
            !app.session_toolbar_context()
                .supports_mode(HeaderStatusMode::Gpu)
        );
        assert_eq!(app.settings.summary().ui_header_status_mode, "gpu");
    });
}

#[test]
fn dates_survive_context_changes_and_hidden_toolbar_has_no_clock_demand() {
    let root = TestConfigDir::new("riftterm-session-toolbar-clock");
    let mut cx = TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_ssh_session(&mut cx, root.path(), "ssh");
    app.update(&mut cx, |app, _| {
        app.settings.set_header_status_mode("datetime".into());
        assert!(app.header_status_clock_should_run());
        app.session.select_active_session("missing");
        assert!(app.header_status_clock_should_run());
        assert!(app.session_toolbar_context().session_id.is_none());
        app.settings.set_header_status_visible(false);
        assert!(!app.header_status_clock_should_run());
    });
}

#[test]
fn show_command_restores_saved_preference_without_selecting_fallback() {
    let root = TestConfigDir::new("riftterm-session-toolbar-show");
    let mut cx = TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_ssh_session(&mut cx, root.path(), "ssh");
    let vcx = session_focus_test_window(&mut cx, &app);
    vcx.update(|window, cx| {
        app.update(cx, |app, cx| {
            for value in [
                "session",
                "resources",
                "host",
                "datetime",
                "gpu",
                "npu",
                "future-mode",
            ] {
                app.settings.set_header_status_mode(value.into());
                app.settings.set_header_status_visible(false);
                assert!(app.title_menu_command_enabled(&TitleMenuCommand::ShowHeaderStatus, cx));
                app.execute_title_menu_command(&TitleMenuCommand::ShowHeaderStatus, window, cx);
                assert!(app.settings.summary().ui_header_status_visible);
                assert_eq!(app.settings.summary().ui_header_status_mode, value);
            }
        })
    });
}

#[test]
fn split_pane_focus_and_settings_tab_cannot_inherit_another_panes_session() {
    use crate::models::{WorkspacePaneNode, WorkspaceSplitDirection};

    let root = TestConfigDir::new("riftterm-session-toolbar-panes");
    let mut cx = TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_ssh_session(&mut cx, root.path(), "ssh");
    app.update(&mut cx, |app, cx| {
        app.settings.set_header_status_mode("resources".into());
        let second = app.session.metadata("ssh").unwrap().clone();
        app.session.register_session_metadata("ssh2", second);
        app.shell.insert_workspace_pane_root(
            "ssh".into(),
            WorkspacePaneNode::Split {
                id: "split".into(),
                direction: WorkspaceSplitDirection::Vertical,
                ratio_percent: 50,
                first: Box::new(WorkspacePaneNode::leaf("ssh")),
                second: Box::new(WorkspacePaneNode::leaf("ssh2")),
            },
        );
        app.rebuild_session_tab_owners();
        app.activate_workspace_pane("ssh2".into(), cx);
        assert_eq!(app.tab_root_for_session("ssh2"), "ssh");
        assert_eq!(
            app.session_toolbar_context().session_id.as_deref(),
            Some("ssh2")
        );
        app.activate_workspace_pane("ssh".into(), cx);
        app.open_settings_workspace_tab(cx);
        assert!(app.session_toolbar_context().session_id.is_none());
        assert_eq!(app.settings.summary().ui_header_status_mode, "resources");
    });
}

#[test]
fn active_pending_and_failed_start_never_target_the_previous_session() {
    use crate::features::session::PendingSessionStart;

    let root = TestConfigDir::new("riftterm-session-toolbar-start-page");
    let mut cx = TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_ssh_session(&mut cx, root.path(), "ssh");
    app.update(&mut cx, |app, _| {
        app.settings.set_header_status_mode("resources".into());
        app.session.simulate_pending_start(
            "pending",
            PendingSessionStart {
                preparing: false,
                offer_serial_reconnect_selection: false,
                mcp_open_operation_id: None,
                requested_ssh_runtime_mode: None,
                attempt: Default::default(),
                connection_name: "New connection".into(),
                launch_config: None,
                requested_at: std::time::Instant::now(),
                kind: riftterm_transport::SessionKind::Ssh,
                ai_execution_profile: Default::default(),
                custom_name: None,
                tab_color: None,
                locked: false,
                after_session_id: None,
                insert_index: None,
                seed_output: None,
                startup_command: None,
                multiplex_key: None,
                source_connection_id: None,
                workspace_split: None,
                tab_placement: None,
                reconnect_session_id: None,
            },
        );
        assert_eq!(app.session.active_id(), Some("ssh"));
        assert!(app.session_toolbar_context().session_id.is_none());
        assert!(!app.header_status_needs_stats());
        app.session.simulate_start_failure("pending");
        assert!(app.session.start_has_active_failed());
        assert!(app.session_toolbar_context().session_id.is_none());
        assert!(!app.header_status_needs_stats());
        app.session.clear_active_start_selection();
        assert!(app.header_status_needs_stats());
    });
}
