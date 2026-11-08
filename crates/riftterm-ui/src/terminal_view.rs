//! `TerminalView` — GPUI view that renders a [`riftterm_terminal::Terminal`].
//!
//! The terminal core owns the VT parser and holds a snapshot [`Grid`] each
//! frame; the host polls [`riftterm_terminal::Terminal::visible_grid`] and
//! this view maps the grid into glyphs. The mapping happens in `render()`: one
//! [`gpui_kit::TextRun`] per visible character, with the cell's
//! foreground/background colors attached, so multi-color output (e.g. syntax
//! highlighting) is drawn without any SGR re-parse.
//!
//! The font, size and font metrics are all inherited from the window's text
//! style via [`TextStyle::to_run`]; we only override per-run color, so there is
//! no font-metric plumbing to keep in sync with GPUI's rendering.

use std::sync::{Arc, Mutex};

use gpui_kit::*;

use riftterm_terminal::{Color, Terminal};

/// xterm-256 standard palette, indices 0..15 (base + bright).
const PALETTE_16: [(u8, u8, u8); 16] = [
    (0x00, 0x00, 0x00), // 0 black
    (0x80, 0x00, 0x00), // 1 red
    (0x00, 0x80, 0x00), // 2 green
    (0x80, 0x80, 0x00), // 3 yellow
    (0x00, 0x00, 0x80), // 4 blue
    (0x80, 0x00, 0x80), // 5 magenta
    (0x00, 0x80, 0x80), // 6 cyan
    (0xc0, 0xc0, 0xc0), // 7 white
    (0x80, 0x80, 0x80), // 8 bright black
    (0xff, 0x00, 0x00), // 9 bright red
    (0x00, 0xff, 0x00), // 10 bright green
    (0xff, 0xff, 0x00), // 11 bright yellow
    (0x00, 0x00, 0xff), // 12 bright blue
    (0xff, 0x00, 0xff), // 13 bright magenta
    (0x00, 0xff, 0xff), // 14 bright cyan
    (0xff, 0xff, 0xff), // 15 bright white
];

/// A GPUI view over a shared [`Terminal`].
pub struct TerminalView {
    /// Shared so the PTY (or any host) can feed bytes into the same parser.
    pub(crate) terminal: Arc<Mutex<Terminal>>,
}

impl TerminalView {
    /// Attach this view to a shared terminal.
    pub fn with_terminal(terminal: Arc<Mutex<Terminal>>) -> Self {
        Self { terminal }
    }

    /// Feed raw bytes (VT sequences / text) into the shared parser.
    pub fn feed(&self, bytes: &[u8]) {
        self.terminal.lock().unwrap().feed(bytes);
    }
}

impl Default for TerminalView {
    fn default() -> Self {
        let terminal = Arc::new(Mutex::new(Terminal::new(24, 80)));
        Self::with_terminal(terminal)
    }
}

/// Convert a `vt100::Color` to a `gpui` Hsla.
fn to_hsla(color: Color) -> Hsla {
    match color {
        Color::Default => Hsla {
            h: 0.0,
            s: 0.0,
            l: 1.0,
            a: 1.0,
        },
        Color::Rgb(r, g, b) => rgb_to_hsla(r, g, b),
        Color::Idx(i) => {
            let (r, g, b) = PALETTE_16[(i as usize) % PALETTE_16.len()];
            rgb_to_hsla(r, g, b)
        }
    }
}

/// Convert 24-bit RGB to a `gpui` Hsla (components in `0..1`).
fn rgb_to_hsla(r: u8, g: u8, b: u8) -> Hsla {
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let light = (max + min) / 2.0;
    let (hue, sat) = if delta == 0.0 {
        (0.0, 0.0)
    } else {
        let sat = delta / (1.0 - (2.0 * light - 1.0).abs());
        let hue = if max == r {
            ((g - b) / delta) % 6.0
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };
        (hue * 60.0 / 360.0, sat)
    };
    Hsla {
        h: hue.max(0.0).min(1.0),
        s: sat.max(0.0).min(1.0),
        l: light.max(0.0).min(1.0),
        a: 1.0,
    }
}

impl Render for TerminalView {
    #[allow(refining_impl_trait)]
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl Element {
        // One snapshot of the live screen for this frame.
        let grid = self.terminal.lock().unwrap().visible_grid();

        // Inherit the window's text style; per-run we only override color.
        // A monospace family keeps every cell the same width so columns line up.
        let mut base = window.text_style().clone();
        base.font_family = "DejaVu Sans Mono".into();
        let default_fg = base.color;
        let default_bg = base.background_color;

        // Build one long string (rows joined by '\n') plus one run per visible
        // character. Wide characters occupy two columns but store a single
        // cell; the continuation column is skipped so the string stays
        // column-aligned.
        //
        // `StyledText::with_runs` treats each `run.len` as a byte offset into
        // the *whole* string, so runs must tile it contiguously: every byte —
        // including the `'\n'` row separators — needs exactly one run or GPUI
        // panics with "invalid text run". The newline run uses the base style
        // (no glyph); each cell's own run already carries the full-bleed
        // background, so rows stay fully painted.
        let mut text = String::new();
        let mut runs: Vec<TextRun> = Vec::new();

        for row in 0..grid.rows {
            let mut col = 0usize;
            while col < grid.cols {
                if let Some(cell) = grid.get(row, col) {
                    let len = cell.character.len();
                    if len == 0 {
                        col += cell.width as usize;
                        continue;
                    }
                    text.push_str(&cell.character);

                    // A `Color::Default` cell falls back to the window's theme
                    // colors so the view honors the host palette.
                    let default_bg_val = default_bg.unwrap_or(Hsla {
                        h: 0.0,
                        s: 0.0,
                        l: 0.0,
                        a: 0.0,
                    });
                    let fg = match cell.foreground {
                        Color::Default => default_fg,
                        other => to_hsla(other),
                    };
                    let bg = match cell.background {
                        Color::Default => default_bg_val,
                        other => to_hsla(other),
                    };

                    // Inverse swaps fg/bg; otherwise use each color as-is.
                    let (color, background_color) = if cell.attributes.inverse {
                        (bg, Some(fg))
                    } else {
                        (fg, Some(bg))
                    };

                    let mut run_style = base.clone();
                    run_style.color = color;
                    run_style.background_color = background_color;
                    runs.push(run_style.to_run(len));

                    // A wide character spans two columns; skip the
                    // continuation cell (which `get` would otherwise return
                    // as blank).
                    col += cell.width as usize;
                } else {
                    col += 1;
                }
            }
            if row + 1 < grid.rows {
                // Run for the newline so the byte offsets stay contiguous.
                text.push('\n');
                runs.push(base.to_run(1));
            }
        }

        StyledText::new(text).with_runs(runs)
    }
}
