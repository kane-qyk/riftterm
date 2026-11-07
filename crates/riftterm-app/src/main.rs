use std::sync::{Arc, Mutex};

use gpui_kit::*;
use riftterm_terminal::Terminal;
use riftterm_ui::TerminalView;

/// Sample output seeded into the spike window: a mix of ANSI colors, wide
/// (CJK) characters, and inverse video to exercise the renderer.
const SAMPLE: &[u8] = b"\x1b[1;32mNetLite\x1b[0m ready \xe2\x80\x94 Rust + GPUI terminal\n\
\x1b[31mRED\x1b[0m \x1b[32mgreen\x1b[0m \x1b[34mblue\x1b[0m \x1b[33myellow\x1b[0m\n\
Wide: \xe4\xbd\xa0\xe5\xa5\xbd\xe6\x84\x9f\xe5\xb0\x9f \x1b[36m\xE2\x80\x94 CJK renders per cell\x1b[0m\n\
inverse: \x1b[7minverse video\x1b[0m done";

fn main() {
    // Seed sample output into the shared terminal before the window mounts.
    let terminal = Arc::new(Mutex::new(Terminal::new(12, 60)));
    terminal.lock().unwrap().feed(SAMPLE);

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx); // MUST be first
            gpui_kit::open_window(
                WindowOptions::default(),
                cx,
                |_, cx| cx.new(|_| TerminalView::with_terminal(terminal.clone())),
            )
            .expect("Failed to open window");
        });
}
