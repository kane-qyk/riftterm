//! 屏幕：主/备用缓冲区管理

use super::grid::Grid;

/// 屏幕状态
#[derive(Debug, Clone)]
pub struct Screen {
    /// 主缓冲区
    primary: Grid,
    /// 备用缓冲区
    alternate: Grid,
    /// 当前活跃缓冲区
    active: ScreenBuffer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScreenBuffer {
    Primary,
    Alternate,
}

impl Screen {
    /// 创建新屏幕
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            primary: Grid::new(rows, cols),
            alternate: Grid::new(rows, cols),
            active: ScreenBuffer::Primary,
        }
    }

    /// 获取当前网格
    pub fn grid(&self) -> &Grid {
        match self.active {
            ScreenBuffer::Primary => &self.primary,
            ScreenBuffer::Alternate => &self.alternate,
        }
    }

    /// 获取当前网格可变引用
    pub fn grid_mut(&mut self) -> &mut Grid {
        match self.active {
            ScreenBuffer::Primary => &mut self.primary,
            ScreenBuffer::Alternate => &mut self.alternate,
        }
    }

    /// 切换到备用缓冲区
    pub fn switch_to_alternate(&mut self) {
        // 切换前保存当前光标
        self.active = ScreenBuffer::Alternate;
    }

    /// 切换回主缓冲区
    pub fn switch_to_primary(&mut self) {
        self.active = ScreenBuffer::Primary;
    }

    /// 是否使用备用缓冲区
    pub fn is_alternate_active(&self) -> bool {
        self.active == ScreenBuffer::Alternate
    }

    /// 清除备用缓冲区
    pub fn clear_alternate(&mut self) {
        self.alternate.clear();
    }

    /// 调整大小
    pub fn resize(&mut self, rows: usize, cols: usize) {
        self.primary.resize(rows, cols);
        self.alternate.resize(rows, cols);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screen_create() {
        let screen = Screen::new(24, 80);
        assert!(!screen.is_alternate_active());
    }

    #[test]
    fn test_screen_switch() {
        let mut screen = Screen::new(24, 80);
        assert!(!screen.is_alternate_active());
        screen.switch_to_alternate();
        assert!(screen.is_alternate_active());
        screen.switch_to_primary();
        assert!(!screen.is_alternate_active());
    }
}
