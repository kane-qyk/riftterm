//! GPUI 终端视图

pub struct TerminalView {
    pub rows: u16,
    pub cols: u16,
    pub font_size: f32,
    pub theme: super::shell::AppTheme,
}

impl TerminalView {
    pub fn new(rows: u16, cols: u16, font_size: f32) -> Self {
        Self {
            rows,
            cols,
            font_size,
            theme: super::shell::AppTheme::default(),
        }
    }

    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.rows = rows;
        self.cols = cols;
    }

    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
    }
}
