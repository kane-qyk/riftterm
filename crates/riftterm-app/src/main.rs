//! RiftTerm (product NetLite) — application shell / window bootstrap.
//!
//! The first runnable target wires a local shell onto a pseudo-terminal and
//! displays it through the GPUI `TerminalView` (see `local_terminal.rs`).

mod local_terminal;

use gpui_kit::*;
use local_terminal::LocalTerminal;

/// Rows/columns for the local terminal window on launch.
const INITIAL_ROWS: u16 = 34;
const INITIAL_COLS: u16 = 100;

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx); // MUST be first
            gpui_kit::open_window(
                WindowOptions::default(),
                cx,
                |_, cx| cx.new(|cx| LocalTerminal::new(INITIAL_ROWS, INITIAL_COLS, cx)),
            )
            .expect("Failed to open window");
        });
}
