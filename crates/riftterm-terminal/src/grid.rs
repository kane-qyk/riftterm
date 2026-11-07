//! Grid model: a plain, GPUI-free snapshot of what the terminal should draw.
//!
//! The renderer reads [`Grid`] and maps [`Color`] into GPUI colors. Keeping this
//! representation decoupled from GPUI lets the terminal core be unit tested and
//! reused by any host.

/// Visual attributes of a cell, derived from the terminal SGR state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Attributes {
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub inverse: bool,
}

/// A single grid cell ready for rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridCell {
    /// Printable characters. Wide cells (CJK/emoji) hold two code units.
    pub character: String,
    /// Cell width in columns: 1 for normal, 2 for wide characters.
    pub width: u8,
    pub foreground: Color,
    pub background: Color,
    pub attributes: Attributes,
}

impl GridCell {
    /// A blank cell filled with the space character at the given position.
    pub fn blank(width: u8) -> Self {
        Self {
            character: " ".into(),
            width,
            foreground: Color::Default,
            background: Color::Default,
            attributes: Attributes::default(),
        }
    }
}

/// A rows x cols grid of cells, row-major.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    pub rows: usize,
    pub cols: usize,
    cells: Vec<GridCell>,
}

impl Grid {
    /// Build an all-blank grid.
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            cells: vec![GridCell::blank(1); rows * cols],
            rows,
            cols,
        }
    }

    /// Total number of cells.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Whether the grid has no cells.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Replace a cell at zero-indexed row/col. Panics out of bounds.
    pub fn set(&mut self, row: usize, col: usize, cell: GridCell) {
        let idx = row * self.cols + col;
        debug_assert!(idx < self.cells.len(), "Grid::set out of bounds");
        self.cells[idx] = cell;
    }

    /// Fetch a cell by zero-indexed row/col.
    pub fn get(&self, row: usize, col: usize) -> Option<&GridCell> {
        if row < self.rows && col < self.cols {
            Some(&self.cells[row * self.cols + col])
        } else {
            None
        }
    }
}

/// Re-export of the parser's color type so the crate stays self-contained.
pub use vt100::Color;
