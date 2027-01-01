use crate::entities::{OverlayStore, StartupRestoreStore, UiStoreHandles};
use crate::features::RiftTermApp;
use crate::features::session::session_runtime::SessionStartFocusTarget;
use crate::features::session::session_runtime::start::dispatch::session_start_focus_target;
use crate::test_support::TestConfigDir;
use gpui::{
    AppContext as _, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Styled as _, TestAppContext, div,
};
use riftterm_core::{AppRuntime, ConnectionType, RuntimeMode};

struct FocusHost {
    app: Entity<RiftTermApp>,
}

impl Render for FocusHost {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let app = self.app.read(cx);
        div()
            .size_full()
            .child(div().track_focus(app.terminal.input_focus()))
    }
}

fn unique_temp_dir(name: &str) -> TestConfigDir {
    TestConfigDir::new(&format!("riftterm-desktop-{name}"))
}
#[test]
fn session_start_focus_target_matches_protocol_surface() {
    let config = |json| serde_json::from_value::<ConnectionType>(json).unwrap();

    for terminal in [
        config(serde_json::json!({"type": "ssh", "host": "host"})),
        config(serde_json::json!({"type": "local_terminal"})),
        config(serde_json::json!({"type": "telnet", "host": "host"})),
        config(serde_json::json!({"type": "serial", "port_name": "COM1"})),
    ] {
        assert_eq!(
            session_start_focus_target(&terminal),
            SessionStartFocusTarget::Terminal
        );
    }
    // Saved remote-desktop configs still deserialize (frozen data contract),
    // and they must resolve to the terminal surface rather than panic.
    for removed in [
        config(serde_json::json!({"type": "rdp", "host": "host"})),
        config(serde_json::json!({"type": "vnc", "host": "host"})),
    ] {
        assert_eq!(
            session_start_focus_target(&removed),
            SessionStartFocusTarget::Terminal
        );
    }
}
#[test]
fn user_started_session_focus_handoff_targets_the_requested_surface() {
    let dir = unique_temp_dir("session-start-focus");
    let mut cx = TestAppContext::single();
    let _test_app_cleanup = crate::test_support::TestAppCleanup::new(&cx);
    let runtime = AppRuntime::from_parts_for_test(
        RuntimeMode::Portable,
        dir.path().to_path_buf(),
        dir.path().join("config"),
        dir.path().join("logs"),
        dir.path().join("cache"),
        None,
    );
    let stores = UiStoreHandles {
        startup_restore: cx.new(|_| StartupRestoreStore::default()),
        overlays: cx.new(|_| OverlayStore::default()),
    };
    let app = cx.new(|cx| RiftTermApp::new(runtime, stores, cx));
    let host_app = app.clone();
    let (_, mut cx) = cx.add_window_view(move |_, _| FocusHost { app: host_app });

    cx.update(|window, cx| {
        let _ = window.draw(cx);
        let stale_focus = cx.focus_handle();
        app.update(cx, |app, cx| {
            app.focus_user_started_session_surface(SessionStartFocusTarget::Terminal, window, cx);
            // Model a menu restoring its old focus after its action returns.
            window.focus(&stale_focus, cx);
        });
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        // The deferred handoff re-asserts terminal focus after the menu's focus.
        assert!(app.read(cx).terminal.input_focus().is_focused(window));
    });
}

#[test]
fn opening_a_saved_connection_of_a_removed_type_shows_the_unsupported_notice() {
    // The plan's conditional startup-restore test is dropped per its escape
    // clause: restore provably cannot queue a removed-type entry. Core's
    // `supports_automatic_start` returns false for every removed type
    // (riftterm-core models/startup.rs), and both restore callers skip
    // unsupported entries (startup_restore_runtime/specified.rs,
    // settings/workspace/startup.rs); the predicate itself is pinned by
    // `startup_restore_skips_removed_session_entries`.
    riftterm_i18n::preload().expect("catalog");
    let dir = unique_temp_dir("removed-type-start");
    let mut cx = TestAppContext::single();
    let _test_app_cleanup = crate::test_support::TestAppCleanup::new(&cx);
    let app =
        crate::features::test_support::app_with_visible_local_session(&mut cx, dir.path(), "local");
    app.update(&mut cx, |app, cx| {
        let removed = [
            serde_json::json!({
                "id": "browser-1",
                "name": "Browser console",
                "type": "browser",
                "url": "https://console.example.test"
            }),
            serde_json::json!({
                "id": "rdp-1",
                "name": "Windows host",
                "type": "rdp",
                "host": "192.168.1.20"
            }),
            serde_json::json!({
                "id": "vnc-1",
                "name": "Remote X",
                "type": "vnc",
                "host": "192.168.1.30"
            }),
            serde_json::json!({
                "id": "spice-1",
                "name": "Virtualized host",
                "type": "spice",
                "endpoint": {"host": "spice.example.test"}
            }),
            serde_json::json!({
                "id": "adb-1",
                "name": "Android device",
                "type": "adb",
                "device": {"kind": "tcp", "host": "127.0.0.1", "port": 5555}
            }),
        ];
        for fixture in removed {
            let connection: riftterm_core::SavedConnection =
                serde_json::from_value(fixture).unwrap();
            let started = app.continue_saved_connection_start(
                connection,
                crate::features::session::SavedConnectionStartOptions::default(),
                cx,
            );
            assert!(
                !started,
                "a removed connection type must not start a session"
            );
            assert_eq!(
                app.shell.status().to_string(),
                rust_i18n::t!("dialog.connectionTypeNoLongerSupported").to_string()
            );
        }
    });
}
