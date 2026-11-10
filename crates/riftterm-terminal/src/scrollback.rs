//! 滚动缓冲区

/// 滚动缓冲区
pub struct ScrollbackBuffer {
    /// 历史行数据
    history: Vec<Vec<u8>>,
    /// 最大行数
    max_lines: usize,
    /// 当前滚动偏移
    scroll_offset: usize,
    /// 是否在底部
    at_bottom: bool,
}

impl ScrollbackBuffer {
    pub fn new(max_lines: usize) -> Self {
        Self {
            history: Vec::new(),
            max_lines,
            scroll_offset: 0,
            at_bottom: true,
        }
    }

    /// 添加新行
    pub fn push_line(&mut self, line: Vec<u8>) {
        if self.history.len() >= self.max_lines {
            self.history.remove(0);
            if !self.at_bottom {
                self.scroll_offset = self.scroll_offset.saturating_sub(1);
            }
        }
        self.history.push(line);
    }

    /// 向上滚动
    pub fn scroll_up(&mut self) {
        if !self.at_bottom {
            self.scroll_offset = (self.scroll_offset + 1).min(self.history.len());
        }
    }

    /// 向下滚动
    pub fn scroll_down(&mut self) {
        if !self.at_bottom {
            if self.scroll_offset > 0 {
                self.scroll_offset -= 1;
            }
            if self.scroll_offset == 0 {
                self.at_bottom = true;
            }
        }
    }

    /// 滚动到顶部
    pub fn scroll_to_top(&mut self) {
        self.scroll_offset = self.history.len();
        self.at_bottom = false;
    }

    /// 滚动到底部
    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = 0;
        self.at_bottom = true;
    }

    /// 是否位于底部
    pub fn at_bottom(&self) -> bool {
        self.at_bottom
    }

    /// 当前可见行数
    pub fn visible_lines(&self) -> usize {
        self.history.len().min(self.max_lines)
    }

    /// 获取当前行 (考虑滚动偏移)
    pub fn current_line(&self) -> Option<&[u8]> {
        let idx = self.history.len().saturating_sub(self.scroll_offset);
        self.history.get(idx).map(|v| &**v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scrollback_push() {
        let mut buf = ScrollbackBuffer::new(10);
        assert!(buf.at_bottom());
        buf.push_line(b"line 1".to_vec());
        assert!(buf.at_bottom());
    }

    #[test]
    fn test_scrollback_scroll() {
        let mut buf = ScrollbackBuffer::new(10);
        buf.scroll_to_top();
        assert!(!buf.at_bottom());
        buf.scroll_down();
        buf.scroll_to_bottom();
        assert!(buf.at_bottom());
    }
}
