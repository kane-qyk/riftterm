//! PTY 会话

use super::channel::Channel;

/// PTY 会话
pub struct PTYSession {
    channel: Channel,
    rows: u16,
    cols: u16,
    term: String,
}

impl PTYSession {
    pub fn new(channel: Channel, rows: u16, cols: u16) -> Self {
        Self {
            channel,
            rows,
            cols,
            term: "xterm-256color".to_string(),
        }
    }

    pub fn channel(&self) -> &Channel {
        &self.channel
    }

    pub fn rows(&self) -> u16 {
        self.rows
    }

    pub fn cols(&self) -> u16 {
        self.cols
    }

    /// 调整终端尺寸
    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.rows = rows;
        self.cols = cols;
    }
}
