//! GPUI 终端视图
//!
//! 包含终端视图组件和渲染逻辑。

use gpui::{
    IntoElement, Render, Styled,
    Window, px,
};
use riftterm_terminal::{
    grid::Color,
    Grid, Renderer,
};

/// GPUI 终端视图
pub struct TerminalView {
    /// 行号
    pub rows: u16,
    /// 列数
    pub cols: u16,
    /// 字体大小
    pub font_size: f32,
    /// 主题
    pub theme: super::shell::AppTheme,
    /// 是否聚焦
    pub focused: bool,
    /// 渲染器
    renderer: Renderer,
    /// 是否显示光标
    show_cursor: bool,
}

impl TerminalView {
    pub fn new(rows: u16, cols: u16, font_size: f32) -> Self {
        Self {
            rows,
            cols,
            font_size,
            theme: super::shell::AppTheme::default(),
            focused: false,
            renderer: Renderer::new(),
            show_cursor: true,
        }
    }

    /// 调整终端尺寸
    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.rows = rows;
        self.cols = cols;
    }

    /// 设置字体大小
    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
    }

    /// 切换光标可见性
    pub fn toggle_cursor(&mut self) {
        self.show_cursor = !self.show_cursor;
    }

    /// 设置聚焦状态
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// 获取光标位置
    pub fn cursor_pos(&self) -> (u16, u16) {
        (self.rows as u16, self.cols as u16)
    }

    /// 将终端颜色转换为 GPUI Hsla
    fn color_to_hsla(&self, color: &Color) -> gpui::Hsla {
        match color {
            Color::Default => self.theme.foreground,
            Color::Ansi(ansi) => {
                let (r, g, b) = ansi.to_rgb();
                gpui::hsla(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
            }
            Color::EightBit(idx) => {
                // 简化处理：使用 256 色索引
                let r = (*idx / 36) % 6 as u8;
                let g = (*idx / 6) % 6 as u8;
                let b = *idx % 6 as u8;
                gpui::hsla(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
            }
            Color::Rgb { r, g, b } => {
                gpui::hsla(*r as f32 / 255.0, *g as f32 / 255.0, *b as f32 / 255.0, 1.0)
            }
        }
    }
}

impl Render for TerminalView {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // 使用 grid 数据创建简单的 div 树
        let grid = Grid::new(self.rows as usize, self.cols as usize);
        let _ = grid;

        let width = px(self.cols as f32 * 8.0);
        let height = px(self.rows as f32 * 12.0);

        // 使用 gpui::Div 构建终端视图
        gpui::div()
            .w(width)
            .h(height)
            .bg(self.theme.background)
            .into_element()
    }
}
