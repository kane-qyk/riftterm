use std::time::{Duration, Instant};

use gpui::TestAppContext;
use riftterm_core::SavedConnection;

use crate::features::test_support::app_with_visible_local_session;
use crate::test_support::{TestAppCleanup, TestConfigDir};

fn saved(protocol: &str) -> SavedConnection {
    serde_json::from_value(serde_json::json!({
        "id": "saved", "name": "same host", "type": protocol,
        "host": "127.0.0.1", "port": 9,
    }))
    .unwrap()
}

#[test]
fn repeated_saved_ssh_opens_create_independent_tabs_before_workers_finish() {
    let root = TestConfigDir::new("riftterm-concurrent-saved-ssh");
    let mut cx = TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, root.path(), "existing");
    app.update(&mut cx, |app, cx| {
        app.continue_saved_connection_start(saved("ssh"), Default::default(), cx);
        app.continue_saved_connection_start(saved("ssh"), Default::default(), cx);
        assert_eq!(app.session.start.pending_count(), 2);
        assert_eq!(app.session_strip_tabs(&None).len(), 3);
        let starts = app.session.start.pending_entries().collect::<Vec<_>>();
        assert_ne!(starts[0].0, starts[1].0);
        assert_ne!(starts[0].1.multiplex_key, starts[1].1.multiplex_key);
        let first = starts[0].0.clone();
        let second = starts[1].0.clone();
        let second_attempt = starts[1].1.attempt.clone();
        app.close_pending_session_start(first, cx);
        assert!(second_attempt.check().is_ok());
        assert_eq!(app.session.start.pending_count(), 1);
        app.close_pending_session_start(second, cx);
    });
}

#[test]
fn cancelled_saved_password_load_cannot_resurrect_a_tab_or_end_its_sibling() {
    let root = TestConfigDir::new("riftterm-cancel-saved-password");
    let mut cx = TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let app = app_with_visible_local_session(&mut cx, root.path(), "existing");
    let mut connection = saved("ftp");
    connection.auth = Some(
        serde_json::from_value(serde_json::json!({
            "mode":"password", "password_id":"missing-test-password", "has_password":true
        }))
        .unwrap(),
    );
    app.update(&mut cx, |app, cx| {
        app.continue_saved_connection_start(connection.clone(), Default::default(), cx);
        let first = app
            .session
            .start
            .pending_entries()
            .next()
            .unwrap()
            .0
            .clone();
        app.continue_saved_connection_start(connection, Default::default(), cx);
        assert_eq!(app.session.start.pending_count(), 2);
        app.close_pending_session_start(first, cx);
        assert_eq!(app.session_strip_tabs(&None).len(), 2);
    });
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        cx.run_until_parked();
        let done = app.update(&mut cx, |app, _| !app.session.start.has_pending());
        if done {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "credential response was not delivered"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    app.update(&mut cx, |app, _| {
        assert!(app.session.start.has_failed());
        assert_eq!(app.session_strip_tabs(&None).len(), 2);
    });
}
