//! 文本选择

use super::grid::Grid;

/// 选择边界
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    pub start_row: usize,
    pub start_col: usize,
    pub end_row: usize,
    pub end_col: usize,
}

impl Selection {
    /// 是否有效
    pub fn is_some(&self) -> bool {
        true
    }

    /// 清除选择
    pub fn clear(&mut self) {
        self.start_row = 0;
        self.start_col = 0;
        self.end_row = 0;
        self.end_col = 0;
    }

    /// 将选择扩展到指定位置
    pub fn extend_to(&mut self, row: usize, col: usize) {
        self.end_row = row;
        self.end_col = col;
    }

    /// 获取选择内容
    pub fn content(&self, grid: &Grid) -> Vec<u8> {
        let mut content = Vec::new();
        let min_row = self.start_row.min(self.end_row);
        let max_row = self.start_row.max(self.end_row);

        for row in min_row..=max_row {
            let min_col = if row == self.start_row.min(self.end_row) {
                self.start_col.min(self.end_col)
            } else {
                0
            };
            let max_col = if row == self.start_row.max(self.end_row) {
                self.start_col.max(self.end_col)
            } else {
                grid.cols - 1
            };

            for col in min_col..=max_col {
                if col < grid.cols {
                    let cell = grid.cell(row, col);
                    let s = cell.as_str();
                    content.extend_from_slice(s);
                }
            }

            if row < max_row && row < grid.rows - 1 {
                content.push(b'\n');
            }
        }

        content
    }
}

/// 选择模式
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionMode {
    /// 字符选择
    Character,
    /// 单词选择
    Word,
    /// 行选择
    Line,
}
