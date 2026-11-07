//! Integration test for the local PTY backend.
//!
//! Spawns a short-lived child that prints a known string, collects the output
//! as it streams over the pty, then feeds it through the real terminal core to
//! confirm the bytes render into the expected grid. This is the one place in
//! the workspace that can actually execute (it needs no GPUI / headless UI),
//! so it exercises the end-to-end `spawn → stream → render` path.

use std::time::{Duration, Instant};

use riftterm_local::{PtySession, PtySpec};
use riftterm_terminal::{Terminal, Grid};

/// Drain the session's output channel until the child exits or the deadline
/// passes, returning everything accumulated.
fn collect(session: &PtySession, timeout: Duration) -> Vec<u8> {
    let deadline = Instant::now() + timeout;
    let mut out = Vec::new();
    loop {
        while let Some(chunk) = session.recv() {
            out.extend_from_slice(&chunk);
        }
        if Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    out
}

fn spec_for_test() -> PtySpec {
    #[cfg(windows)]
    {
        PtySpec {
            command: "cmd.exe".to_string(),
            args: vec!["/c".to_string(), "echo hello-world".to_string()],
            env: vec![],
            cwd: None,
            rows: 10,
            cols: 40,
        }
    }
    #[cfg(not(windows))]
    {
        PtySpec {
            command: "/bin/sh".to_string(),
            args: vec!["-c".to_string(), "printf hello-world".to_string()],
            env: vec![],
            cwd: None,
            rows: 10,
            cols: 40,
        }
    }
}

#[test]
fn child_output_streams_through_pty_and_renders() {
    let spec = spec_for_test();
    let session = PtySession::spawn(spec).expect("failed to spawn local pty");
    let out = collect(&session, Duration::from_secs(5));
    assert!(!out.is_empty(), "child produced no output");

    let text = String::from_utf8_lossy(&out);
    assert!(
        text.contains("hello-world"),
        "child output did not contain the expected text: {text:?}"
    );

    // Feed the raw bytes through the real terminal core and verify the grid
    // actually contains the rendered text.
    let mut term = Terminal::new(10, 40);
    term.feed(&out);
    let grid: Grid = term.visible_grid();
    let mut rendered = String::new();
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            if let Some(cell) = grid.get(row, col) {
                rendered.push_str(&cell.character);
            }
        }
        rendered.push('\n');
    }
    assert!(
        rendered.contains("hello-world"),
        "rendered grid is missing the child output: {rendered:?}"
    );
}

#[test]
fn session_reports_child_exit() {
    let spec = spec_for_test();
    let session = PtySession::spawn(spec).expect("failed to spawn local pty");

    // Drain output, then wait for the child to exit.
    let _ = collect(&session, Duration::from_secs(5));

    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if session.try_wait().is_some() {
            return; // child exited, as expected
        }
        if Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("child never reported exit");
}
