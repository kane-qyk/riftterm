//! Terminal core: wraps the VT parser and exposes the live screen to a renderer.
//!
//! Per the project architecture this type intentionally holds no GPUI state.
//! Output flows in via [`Terminal::feed`]; the host polls [`Terminal::visible_grid`]
//! each frame and draws it.

use core::num::NonZeroU16;

use crate::grid::{Attributes, Grid, GridCell};

/// Live state of a terminal emulator backed by the `vt100` parser.
pub struct Terminal {
    parser: vt100::Parser,
    rows: u16,
    cols: u16,
    /// Set when new output has arrived; cleared by the renderer after draw.
    pub dirty: bool,
}

impl Terminal {
    /// Create a terminal of the given size. `rows`/`cols` are 1-based.
    pub fn new(rows: u16, cols: u16) -> Self {
        Self {
            parser: vt100::Parser::new(
                NonZeroU16::new(rows.max(1)).unwrap(),
                NonZeroU16::new(cols.max(1)).unwrap(),
                // Scrollback is populated in a later milestone (T5).
                0,
            ),
            rows: rows.max(1),
            cols: cols.max(1),
            dirty: false,
        }
    }

    /// Feed raw bytes from the PTY/SSH channel to the parser.
    pub fn feed(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        self.parser.process(bytes);
        self.dirty = true;
    }

    /// Resize the terminal. The parser re-flowes characters to the new size.
    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.rows = rows.max(1);
        self.cols = cols.max(1);
        self.parser.set_size(
            NonZeroU16::new(self.rows).unwrap(),
            NonZeroU16::new(self.cols).unwrap(),
        );
        self.dirty = true;
    }

    /// Current size as (rows, cols), 1-based.
    pub fn size(&self) -> (u16, u16) {
        (self.rows, self.cols)
    }

    /// Whether the alternate screen buffer is active.
    pub fn is_alternate_buffer(&self) -> bool {
        self.parser.screen().alternate_screen()
    }

    /// Take a snapshot of the visible grid. Clears the [`Terminal::dirty`] flag.
    pub fn visible_grid(&mut self) -> Grid {
        self.dirty = false;
        let screen = self.parser.screen();
        let (rows, cols) = screen.size();
        let rows = rows.get() as usize;
        let cols = cols.get() as usize;
        let mut grid = Grid::new(rows, cols);
        for r in 0..rows {
            for c in 0..cols {
                if let Some(cell) = screen.cell(r as u16, c as u16) {
                    if cell.is_wide_continuation() {
                        // Skip continuation cells of a wide character.
                        continue;
                    }
                    let width = if cell.is_wide() { 2 } else { 1 };
                    // vt100 reports blank cells as empty; normalize to a space so
                    // every visible cell holds exactly one glyph for the renderer.
                    let character = if cell.contents().is_empty() {
                        " ".to_string()
                    } else {
                        cell.contents().to_string()
                    };
                    grid.set(
                        r,
                        c,
                        GridCell {
                            character,
                            width,
                            foreground: cell.fgcolor(),
                            background: cell.bgcolor(),
                            attributes: Attributes {
                                bold: cell.bold(),
                                dim: cell.dim(),
                                italic: cell.italic(),
                                underline: cell.underline(),
                                inverse: cell.inverse(),
                            },
                        },
                    );
                }
            }
        }
        grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Color;

    #[test]
    fn feeds_plain_text_row_by_row() {
        let mut t = Terminal::new(5, 20);
        t.feed(b"Hello\r\nWorld");
        let grid = t.visible_grid();
        // Each character occupies its own cell.
        assert_eq!(grid.get(0, 0).unwrap().character.as_str(), "H");
        assert_eq!(grid.get(0, 4).unwrap().character.as_str(), "o");
        assert_eq!(grid.get(1, 0).unwrap().character.as_str(), "W");
        assert_eq!(grid.get(1, 4).unwrap().character.as_str(), "d");
        // Remaining columns are blank.
        assert_eq!(grid.get(0, 5).unwrap().character.as_str(), " ");
    }

    #[test]
    fn cursor_positioning_places_characters() {
        let mut t = Terminal::new(5, 20);
        // Move cursor to row 2, col 3 (1-based), then print "X".
        t.feed(b"\x1b[2;3HX");
        let grid = t.visible_grid();
        // Zero-indexed: row 1, col 2.
        assert_eq!(grid.get(1, 2).unwrap().character.as_str(), "X");
    }

    #[test]
    fn ansi_color_sets_foreground() {
        let mut t = Terminal::new(5, 20);
        t.feed(b"\x1b[31mRED\x1b[0m");
        let grid = t.visible_grid();
        match grid.get(0, 0).unwrap().foreground {
            Color::Default => panic!("expected non-default foreground color"),
            _ => {}
        }
    }

    #[test]
    fn resize_keeps_existing_rows() {
        let mut t = Terminal::new(5, 20);
        t.feed(b"content");
        t.resize(5, 40);
        let grid = t.visible_grid();
        assert_eq!(grid.cols, 40);
        assert_eq!(grid.get(0, 0).unwrap().character.as_str(), "c");
        assert_eq!(grid.get(0, 6).unwrap().character.as_str(), "t");
    }

    #[test]
    fn wide_characters_marked_as_width_two() {
        let mut t = Terminal::new(5, 20);
        t.feed("你好".as_bytes());
        let grid = t.visible_grid();
        assert_eq!(grid.get(0, 0).unwrap().character.as_str(), "你");
        assert_eq!(grid.get(0, 0).unwrap().width, 2);
        // Second wide char starts at column 2 (col 1 is its continuation).
        assert_eq!(grid.get(0, 2).unwrap().character.as_str(), "好");
        assert_eq!(grid.get(0, 2).unwrap().width, 2);
    }
}
