//! 终端网格：字符缓冲区、光标、单元格属性

use serde::{Deserialize, Serialize};

/// 单元格属性
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellAttributes {
    pub foreground: Option<Color>,
    pub background: Option<Color>,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub inverse: bool,
    pub hidden: bool,
    pub strikethrough: bool,
}

impl Default for CellAttributes {
    fn default() -> Self {
        Self {
            foreground: None,
            background: None,
            bold: false,
            dim: false,
            italic: false,
            underline: false,
            inverse: false,
            hidden: false,
            strikethrough: false,
        }
    }
}

/// 终端颜色
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Color {
    /// 默认前景/背景色
    Default,
    /// 8 色
    Ansi(AnsiColor),
    /// 256 色
    EightBit(u8),
    /// True Color (RGB)
    Rgb {
        r: u8,
        g: u8,
        b: u8,
    },
}

/// ANSI 标准色
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnsiColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
}

impl AnsiColor {
    pub fn to_rgb(&self) -> (u8, u8, u8) {
        match self {
            AnsiColor::Black => (0x00, 0x00, 0x00),
            AnsiColor::Red => (0x80, 0x00, 0x00),
            AnsiColor::Green => (0x00, 0x80, 0x00),
            AnsiColor::Yellow => (0x80, 0x80, 0x00),
            AnsiColor::Blue => (0x00, 0x00, 0x80),
            AnsiColor::Magenta => (0x80, 0x00, 0x80),
            AnsiColor::Cyan => (0x00, 0x80, 0x80),
            AnsiColor::White => (0xC0, 0xC0, 0xC0),
            AnsiColor::BrightBlack => (0x80, 0x80, 0x80),
            AnsiColor::BrightRed => (0xFF, 0x00, 0x00),
            AnsiColor::BrightGreen => (0x00, 0xFF, 0x00),
            AnsiColor::BrightYellow => (0xFF, 0xFF, 0x00),
            AnsiColor::BrightBlue => (0x00, 0x00, 0xFF),
            AnsiColor::BrightMagenta => (0xFF, 0x00, 0xFF),
            AnsiColor::BrightCyan => (0x00, 0xFF, 0xFF),
            AnsiColor::BrightWhite => (0xFF, 0xFF, 0xFF),
        }
    }
}

/// 终端光标状态
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorState {
    /// 行 (0-indexed)
    pub row: usize,
    /// 列 (0-indexed)
    pub col: usize,
    /// 是否可见
    pub visible: bool,
    /// 是否闪烁
    pub blink: bool,
}

impl Default for CursorState {
    fn default() -> Self {
        Self {
            row: 0,
            col: 0,
            visible: true,
            blink: true,
        }
    }
}

/// 终端字符单元格
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// 字符 (多字节字符可能有多项)
    pub chars: [u8; 4],
    /// 字符长度
    pub len: usize,
    /// 前景色
    pub foreground: Option<Color>,
    /// 背景色
    pub background: Option<Color>,
    /// 属性
    pub attributes: CellAttributes,
}

impl Cell {
    /// 创建一个空白单元格
    pub fn blank(attributes: CellAttributes) -> Self {
        Self {
            chars: [0, 0, 0, 0],
            len: 0,
            foreground: None,
            background: None,
            attributes,
        }
    }

    /// 获取显示的字符
    pub fn as_str(&self) -> &[u8] {
        &self.chars[..self.len]
    }
}

/// 终端网格
#[derive(Debug, Clone)]
pub struct Grid {
    /// 行数
    pub rows: usize,
    /// 列数
    pub cols: usize,
    /// 当前屏幕数据 (扁平化存储)
    pub data: Vec<Cell>,
    /// 光标位置
    pub cursor: CursorState,
    /// 光标属性
    pub cursor_attributes: CellAttributes,
    /// 等待 CSI 参数
    pub waiting_for_csi: bool,
    /// 备用缓冲区标记
    pub alt_buffer_active: bool,
}

impl Grid {
    /// 创建新网格
    pub fn new(rows: usize, cols: usize) -> Self {
        let default_attr = CellAttributes::default();
        let len = rows * cols;
        let data = vec![Cell::blank(default_attr.clone()); len];
        Self {
            rows,
            cols,
            data,
            cursor: CursorState::default(),
            cursor_attributes: default_attr,
            waiting_for_csi: false,
            alt_buffer_active: false,
        }
    }

    /// 获取单元格引用
    pub fn cell(&self, row: usize, col: usize) -> &Cell {
        &self.data[row * self.cols + col]
    }

    /// 获取单元格可变引用
    pub fn cell_mut(&mut self, row: usize, col: usize) -> &mut Cell {
        &mut self.data[row * self.cols + col]
    }

    /// 设置光标位置
    pub fn set_cursor(&mut self, row: usize, col: usize) {
        self.cursor.row = row.min(self.rows.saturating_sub(1));
        self.cursor.col = col.min(self.cols.saturating_sub(1));
    }

    /// 移动到下一行
    pub fn next_line(&mut self) {
        if self.cursor.row >= self.rows.saturating_sub(1) {
            // 光标在底部，不换行
            return;
        }
        self.cursor.row += 1;
        self.cursor.col = 0;
    }

    /// 移动光标到列 0 并换行
    pub fn carriage_return(&mut self) {
        self.cursor.col = 0;
    }

    /// 水平制表符
    pub fn tab(&mut self) {
        // 跳到下一个 8 的倍数
        self.cursor.col = ((self.cursor.col / 8 + 1) * 8).min(self.cols - 1);
    }

    /// 清屏
    pub fn clear(&mut self) {
        let blank = Cell::blank(CellAttributes::default());
        for cell in &mut self.data {
            *cell = blank.clone();
        }
        self.cursor.row = 0;
        self.cursor.col = 0;
    }

    /// 切换主/备用缓冲区
    pub fn toggle_alt_buffer(&mut self) {
        self.alt_buffer_active = !self.alt_buffer_active;
    }

    /// 调整大小
    pub fn resize(&mut self, new_rows: usize, new_cols: usize) {
        if new_rows == self.rows && new_cols == self.cols {
            return;
        }
        let old_data = std::mem::replace(
            &mut self.data,
            vec![Cell::blank(CellAttributes::default()); new_rows * new_cols],
        );
        let old_rows = std::mem::replace(&mut self.rows, new_rows);
        let old_cols = std::mem::replace(&mut self.cols, new_cols);
        let old_cursor_row = std::mem::replace(&mut self.cursor.row, 0);
        let old_cursor_col = std::mem::replace(&mut self.cursor.col, 0);

        // 复制数据到新网格 (从左上角开始)
        for row in 0..new_rows.min(old_rows) {
            for col in 0..new_cols.min(old_cols) {
                let new_idx = row * new_cols + col;
                let old_idx = row * old_cols + col;
                self.data[new_idx] = old_data[old_idx].clone();
            }
        }
        self.cursor.row = old_cursor_row.min(new_rows - 1);
        self.cursor.col = old_cursor_col.min(new_cols - 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_create() {
        let grid = Grid::new(24, 80);
        assert_eq!(grid.rows, 24);
        assert_eq!(grid.cols, 80);
        assert_eq!(grid.cursor.row, 0);
        assert_eq!(grid.cursor.col, 0);
    }

    #[test]
    fn test_grid_set_cursor() {
        let mut grid = Grid::new(24, 80);
        grid.set_cursor(10, 20);
        assert_eq!(grid.cursor.row, 10);
        assert_eq!(grid.cursor.col, 20);
    }

    #[test]
    fn test_grid_next_line() {
        let mut grid = Grid::new(24, 80);
        grid.set_cursor(5, 10);
        grid.next_line();
        assert_eq!(grid.cursor.row, 6);
        assert_eq!(grid.cursor.col, 0);
    }

    #[test]
    fn test_grid_resize() {
        let mut grid = Grid::new(24, 80);
        grid.set_cursor(10, 40);
        grid.resize(50, 100);
        assert_eq!(grid.rows, 50);
        assert_eq!(grid.cols, 100);
        assert_eq!(grid.cursor.row, 10);
        assert_eq!(grid.cursor.col, 40);
    }
}
