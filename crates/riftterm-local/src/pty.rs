//! 本地 PTY 管理

/// 本地 PTY
pub struct LocalPTY {
    #[cfg(windows)]
    conpty_handle: isize,
    #[cfg(unix)]
    fd: i32,
    rows: u16,
    cols: u16,
}

impl LocalPTY {
    pub fn new(rows: u16, cols: u16) -> Self {
        Self {
            #[cfg(windows)]
            conpty_handle: 0,
            #[cfg(unix)]
            fd: 0,
            rows,
            cols,
        }
    }

    pub fn rows(&self) -> u16 {
        self.rows
    }

    pub fn cols(&self) -> u16 {
        self.cols
    }

    /// 调整大小
    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.rows = rows;
        self.cols = cols;
    }
}
