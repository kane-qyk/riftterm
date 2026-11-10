//! 渲染器：网格 -> 显示输出
//!
//! 负责将 Grid 的内容转换为渲染指令 (脏区域计算等)。

use super::grid::{Color, Cell, CellAttributes, Grid};

/// 脏区域
#[derive(Debug, Clone)]
pub struct DirtyRegion {
    pub min_row: usize,
    pub max_row: usize,
    pub min_col: usize,
    pub max_col: usize,
}

impl DirtyRegion {
    pub fn is_empty(&self) -> bool {
        self.min_row > self.max_row || self.min_col > self.max_col
    }

    pub fn row_count(&self) -> usize {
        (self.max_row - self.min_row + 1).max(0)
    }

    pub fn col_count(&self) -> usize {
        (self.max_col - self.min_col + 1).max(0)
    }
}

/// 渲染器
pub struct Renderer {
    /// 脏区域
    dirty: DirtyRegion,
    /// 是否需要完全重绘
    full_redraw: bool,
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            dirty: DirtyRegion {
                min_row: usize::MAX,
                max_row: 0,
                min_col: usize::MAX,
                max_col: 0,
            },
            full_redraw: false,
        }
    }

    /// 标记脏区域
    pub fn mark_dirty(&mut self, row: usize, col: usize) {
        self.dirty.min_row = self.dirty.min_row.min(row);
        self.dirty.max_row = self.dirty.max_row.max(row);
        self.dirty.min_col = self.dirty.min_col.min(col);
        self.dirty.max_col = self.dirty.max_col.max(col);
    }

    /// 清除脏区域
    pub fn clear_dirty(&mut self) {
        self.dirty = DirtyRegion {
            min_row: usize::MAX,
            max_row: 0,
            min_col: usize::MAX,
            max_col: 0,
        };
        self.full_redraw = false;
    }

    /// 标记完全重绘
    pub fn mark_full_redraw(&mut self) {
        self.full_redraw = true;
    }

    /// 获取脏区域
    pub fn dirty_region(&self) -> &DirtyRegion {
        &self.dirty
    }

    /// 是否需要完全重绘
    pub fn needs_full_redraw(&self) -> bool {
        self.full_redraw
    }

    /// 获取渲染行数据
    pub fn render_rows(&self, grid: &Grid) -> Vec<Vec<(char, Color, Color)>> {
        let start = if self.dirty.min_row == usize::MAX { 0 } else { self.dirty.min_row };
        let end = if self.dirty.max_row == 0 { grid.rows } else { self.dirty.max_row + 1 };

        let mut rows = Vec::new();
        for row in start..end {
            let mut line = Vec::new();
            let col_start = if self.dirty.min_col == usize::MAX { 0 } else { self.dirty.min_col };
            let col_end = if self.dirty.max_col == 0 { grid.cols } else { self.dirty.max_col + 1 };

            for col in col_start..col_end {
                if col < grid.cols {
                    let cell = grid.cell(row, col);
                    let s = cell.as_str();
                    let ch = if s.len() == 1 {
                        s[0] as char
                    } else if s.len() >= 2 {
                        char::from_u32(u32::from(s[0]) << 8 | u32::from(s[1])).unwrap_or('?')
                    } else {
                        ' '
                    };
                    let fg = cell.foreground.as_ref().unwrap_or(&Color::Default).clone();
                    let bg = cell.background.as_ref().unwrap_or(&Color::Default).clone();
                    line.push((ch, fg, bg));
                }
            }
            rows.push(line);
        }
        rows
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}
