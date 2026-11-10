//! 终端输入处理
//!
//! 处理键盘输入，生成相应的 VT 序列。

/// 终端输入
pub struct InputHandler;

impl InputHandler {
    pub fn new() -> Self {
        Self
    }

    /// 处理按键
    pub fn handle_key(&self, key: &str) -> Vec<u8> {
        match key {
            "Up" => b"\x1b[A".to_vec(),
            "Down" => b"\x1b[B".to_vec(),
            "Right" => b"\x1b[C".to_vec(),
            "Left" => b"\x1b[D".to_vec(),
            "Enter" => b"\r".to_vec(),
            "Backspace" => b"\x08".to_vec(),
            "Tab" => b"\t".to_vec(),
            "Escape" => b"\x1b".to_vec(),
            "Delete" => b"\x1b[3~".to_vec(),
            "Insert" => b"\x1b[2~".to_vec(),
            "Home" => b"\x1b[H".to_vec(),
            "End" => b"\x1b[F".to_vec(),
            "PageUp" => b"\x1b[5~".to_vec(),
            "PageDown" => b"\x1b[6~".to_vec(),
            _ => vec![],
        }
    }

    /// 生成 Ctrl+字符的编码
    pub fn ctrl_char(&self, c: u8) -> Vec<u8> {
        vec![c & 0x1f]
    }

    /// 生成 Shift+字符的编码
    pub fn shift_char(&self, c: u8) -> Vec<u8> {
        // Shift 字符通常直接发送
        vec![c]
    }

    /// 生成终端报告序列 (鼠标)
    pub fn mouse_sequence(&self, button: u8, x: u32, y: u32) -> Vec<u8> {
        // SGR 鼠标事件: ESC [ < button;x;y;m
        let mut seq = vec![b'\x1b', b'[', b'<', button as u8 + b'0' as u8];
        seq.extend_from_slice(&(x + 1).to_string().as_bytes());
        seq.push(b';');
        seq.extend_from_slice(&(y + 1).to_string().as_bytes());
        seq.extend_from_slice(b"m");
        seq
    }
}

impl Default for InputHandler {
    fn default() -> Self {
        Self::new()
    }
}
