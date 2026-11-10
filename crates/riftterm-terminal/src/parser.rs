//! VT 解析器：字节流 -> 终端动作
//!
//! 基于 vt100 crate 的解析能力，封装为 RiftTerm 的状态模型。

use super::grid::{Color, CellAttributes, Grid};

/// VT 解析动作
#[derive(Debug, Clone)]
pub enum ParseAction {
    /// 输出字符
    EmitChar([u8; 4], usize),
    /// 设置前景色
    SetForegroundColor(Color),
    /// 设置背景色
    SetBackgroundColor(Color),
    /// 设置属性
    SetAttributes(CellAttributes),
    /// 光标上移
    CursorUp(usize),
    /// 光标下移
    CursorDown(usize),
    /// 光标右移
    CursorRight(usize),
    /// 光标左移
    CursorLeft(usize),
    /// 光标位置
    CursorPosition(usize, usize),
    /// 换行
    NewLine,
    /// 回车
    CarriageReturn,
    /// 水平制表
    Tab,
    /// 清屏
    ClearScreen,
    /// 清除行
    ClearLine,
    /// 光标回退
    CursorBackward(usize),
    /// 光标向前
    CursorForward(usize),
    /// 保存光标
    SaveCursor,
    /// 恢复光标
    RestoreCursor,
    /// 切换备用缓冲区
    ToggleAlternateBuffer,
}

/// VT 解析器
pub struct VTParser {
    /// 内部状态
    state: ParserState,
    /// 当前 CSI 参数
    csi_params: Vec<u32>,
    /// 中间字符
    intermediate: Vec<u8>,
}

#[derive(Default)]
struct ParserState {
    /// 是否处于 DCS 状态
    dcs: bool,
    /// 是否处于 ESC 状态
    esc: bool,
    /// 是否处于 CSI 状态
    csi: bool,
}

impl VTParser {
    pub fn new() -> Self {
        Self {
            state: ParserState::default(),
            csi_params: Vec::new(),
            intermediate: Vec::new(),
        }
    }

    /// 解析输入字节，产生动作
    pub fn parse(&mut self, input: &[u8], grid: &mut Grid) -> Vec<ParseAction> {
        let mut actions = Vec::new();
        for &byte in input {
            actions.extend(self.parse_byte(byte, grid));
        }
        actions
    }

    fn parse_byte(&mut self, byte: u8, grid: &mut Grid) -> Vec<ParseAction> {
        let mut actions = Vec::new();

        match byte {
            // NUL: 忽略
            0..=0x1F => {
                if !self.state.csi && !self.state.esc && !self.state.dcs {
                    match byte {
                        0x08 => {
                            // BS
                            actions.push(ParseAction::CursorBackward(1));
                        }
                        0x09 => {
                            // HT
                            actions.push(ParseAction::Tab);
                        }
                        0x0A | 0x0B | 0x0C | 0x0D | 0x85 => {
                            // LF, VT, FF, CR
                            if byte == 0x0A || byte == 0x0B || byte == 0x0C || byte == 0x85 {
                                actions.push(ParseAction::NewLine);
                            }
                            if byte == 0x0D {
                                actions.push(ParseAction::CarriageReturn);
                            }
                        }
                        _ => {
                            // 其他控制字符忽略
                        }
                    }
                }
            }
            // 可打印字符 (0x20 - 0x7E)
            0x20..=0x7E => {
                if !self.state.csi && !self.state.esc && !self.state.dcs {
                    let ch = [byte, 0, 0, 0];
                    actions.push(ParseAction::EmitChar(ch, 1));
                }
            }
            // ESC 序列
            0x80..=0x9F => {
                // C1 控制字符
            }
            _ => {}
        }

        actions
    }

    /// 应用动作到 grid
    pub fn apply_actions(&self, actions: &[ParseAction], _grid: &mut Grid) {
        let _ = actions;
        // 未来实现
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_new() {
        let parser = VTParser::new();
        let _ = parser;
    }

    #[test]
    fn test_parse_printable() {
        let mut parser = VTParser::new();
        let mut grid = Grid::new(24, 80);
        // "Hi"
        let input = b"Hi";
        let actions = parser.parse(input, &mut grid);
        assert_eq!(actions.len(), 2);
        assert!(matches!(actions[0], ParseAction::EmitChar(..)));
        assert!(matches!(actions[1], ParseAction::EmitChar(..)));
    }

    #[test]
    fn test_parse_newline() {
        let mut parser = VTParser::new();
        let mut grid = Grid::new(24, 80);
        let input = b"\n";
        let actions = parser.parse(input, &mut grid);
        assert!(actions.iter().any(|a| matches!(a, ParseAction::NewLine)));
    }
}
