//! Verifies that a real interactive shell produces output over the pty.
//!
//! This is the scenario the on-screen local terminal renders: unlike the
//! short-lived `printf` child in `local_pty.rs`, an interactive shell runs
//! forever and echoes its prompt, so this test proves the spawn→stream→render
//! path the GPUI view actually consumes.

use std::time::{Duration, Instant};

use riftterm_local::{PtySession, PtySpec};
use riftterm_terminal::Terminal;

/// Drain the session's output channel until the deadline passes.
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

#[test]
fn interactive_shell_emits_prompt_over_pty() {
    // `bash` with a known PS1. An interactive shell always echoes its prompt,
    // so a capture containing the marker proves the spawn→stream path end to end.
    if std::process::Command::new("bash").arg("--version").output().is_err() {
        // Not installed here; still covered by the other pty tests.
        eprintln!("bash not found on PATH; skipping interactive prompt test");
        return;
    }

    let spec = PtySpec {
        command: "bash".to_string(),
        // --norc/--noprofile keep output deterministic; -i makes it interactive
        // so it prints PS1 as its prompt.
        args: vec![
            "--norc".to_string(),
            "--noprofile".to_string(),
            "-i".to_string(),
        ],
        env: vec![("PS1".to_string(), "riftterm-prompt>".to_string())],
        cwd: None,
        rows: 24,
        cols: 80,
    };

    let session = PtySession::spawn(spec).expect("failed to spawn interactive bash");
    let out = collect(&session, Duration::from_secs(5));
    let text = String::from_utf8_lossy(&out);
    assert!(!out.is_empty(), "interactive shell produced no output");
    assert!(
        text.contains("riftterm-prompt>"),
        "interactive prompt not found in output: {text:?}"
    );

    // Feed the real bytes through the terminal core and confirm the prompt is
    // actually painted into the visible grid.
    let mut term = Terminal::new(24, 80);
    term.feed(&out);
    let (rows, cols) = (term.size().0 as usize, term.size().1 as usize);
    let grid = term.visible_grid();
    let mut rendered = String::new();
    for row in 0..rows {
        for col in 0..cols {
            if let Some(cell) = grid.get(row, col) {
                rendered.push_str(&cell.character);
            }
        }
        rendered.push('\n');
    }
    assert!(
        rendered.contains("riftterm-prompt>"),
        "interactive prompt not rendered into the grid: {rendered:?}"
    );
}
