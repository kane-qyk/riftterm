//! Local pseudo-terminal backed terminal view.
//!
//! [`LocalTerminal`] owns a [`LocalSession`] — a PTY transport plus the shared
//! [`riftterm_terminal::Terminal`] it feeds. Its [`Render`] impl drains the
//! session into the terminal every frame and renders the generic
//! [`riftterm_ui::TerminalView`]; a key handler forwards keystrokes to the child
//! shell so the local shell becomes interactive.

use std::sync::{Arc, Mutex};

use gpui_kit::*;
use riftterm_local::{PtySession, PtySpec};
use riftterm_terminal::Terminal;
use riftterm_ui::TerminalView;

/// A local PTY transport plus the shared terminal it feeds.
///
/// Kept separate from the view so it can be unit tested without GPUI and so the
/// transport is easy to swap for an SSH-backed session later.
pub struct LocalSession {
    pty: PtySession,
    pub terminal: Arc<Mutex<Terminal>>,
}

impl LocalSession {
    fn spawn(spec: PtySpec) -> Result<Self, Box<dyn std::error::Error>> {
        let pty = PtySession::spawn(spec.clone())?;
        let terminal = Arc::new(Mutex::new(Terminal::new(spec.rows, spec.cols)));
        Ok(Self { pty, terminal })
    }

    /// Drain any buffered child output into the terminal. Returns `true` once
    /// the child process has exited.
    fn tick(&self) -> bool {
        if let Some(chunk) = self.pty.recv() {
            if !chunk.is_empty() {
                self.terminal.lock().unwrap().feed(&chunk);
            }
        }
        self.pty.try_wait().is_some()
    }

    /// Forward bytes (keystrokes, paste) to the child. No-ops on empty input.
    fn write_input(&self, bytes: &[u8]) {
        if !bytes.is_empty() {
            self.pty.write(bytes);
        }
    }
}

/// A terminal view driven by a local shell on a pseudo-terminal.
pub struct LocalTerminal {
    session: LocalSession,
    view: Entity<TerminalView>,
    focus: FocusHandle,
    exited: bool,
}

impl LocalTerminal {
    /// Create a local terminal of the given size (1-based rows/cols) backed by
    /// the user's default interactive shell.
    pub fn new(rows: u16, cols: u16, cx: &mut Context<Self>) -> Self {
        let spec = PtySpec {
            rows,
            cols,
            ..Default::default()
        };
        let session = LocalSession::spawn(spec).expect("failed to spawn local pty");
        let view = cx.new(|_| TerminalView::with_terminal(session.terminal.clone()));
        let focus = cx.focus_handle();
        Self {
            session,
            view,
            focus,
            exited: false,
        }
    }
}

impl Render for LocalTerminal {
    #[allow(refining_impl_trait)]
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl Element {
        if !self.exited {
            self.exited = self.session.tick();
        }

        div()
            .track_focus(&self.focus)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _event, window, cx| {
                window.focus(&this.focus, cx);
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                let stroke = &event.keystroke;
                // A PTY in raw mode (as the interactive shell runs in) reads
                // control bytes, not printable characters. Map the keys a shell
                // needs specially: Enter becomes CR (`\r`), Backspace becomes
                // DEL (`\x7f`). Everything else forwards its typed `key_char`.
                let input: Vec<u8> = match stroke.key.as_str() {
                    "Enter" => b"\r".to_vec(),
                    "Backspace" => b"\x7f".to_vec(),
                    _ => stroke.key_char.as_deref().map(|s| s.as_bytes().to_vec()).unwrap_or_default(),
                };
                if !input.is_empty() {
                    this.session.write_input(&input);
                }
                cx.notify();
            }))
            .child(self.view.clone())
    }
}
