//! GPUI 终端视图
//!
//! 包含终端视图组件和渲染逻辑。

use gpui::{Div, IntoElement, InteractiveElement, ParentElement, Render, Styled, Window, px};
use riftterm_terminal::{grid::Color, Grid, Renderer};
use std::sync::{Arc, Mutex as StdMutex};

/// GPUI 终端视图
pub struct TerminalView {
    pub rows: u16,
    pub cols: u16,
    pub font_size: f32,
    pub theme: super::shell::AppTheme,
    pub focused: bool,
    renderer: Renderer,
    pub show_cursor: bool,
    pub grid: Arc<StdMutex<Grid>>,
}

impl TerminalView {
    pub fn new(rows: u16, cols: u16, font_size: f32) -> Self {
        let grid = Arc::new(StdMutex::new(Grid::new(rows as usize, cols as usize)));
        Self {
            rows, cols, font_size,
            theme: super::shell::AppTheme::default(),
            focused: false,
            renderer: Renderer::new(),
            show_cursor: true,
            grid,
        }
    }

    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.rows = rows;
        self.cols = cols;
        let mut grid = self.grid.lock().unwrap();
        grid.resize(rows as usize, cols as usize);
    }

    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
    }

    pub fn toggle_cursor(&mut self) {
        self.show_cursor = !self.show_cursor;
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    pub fn cursor_pos(&self) -> (u16, u16) {
        let grid = self.grid.lock().unwrap();
        (grid.cursor.row as u16, grid.cursor.col as u16)
    }

    pub fn grid(&self) -> &Arc<StdMutex<Grid>> {
        &self.grid
    }

    fn color_to_hsla(&self, color: &Color) -> gpui::Hsla {
        match color {
            Color::Default => self.theme.foreground,
            Color::Ansi(ansi) => {
                let (r, g, b) = ansi.to_rgb();
                gpui::hsla(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
            }
            Color::EightBit(idx) => {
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

    fn render_lines(&self) -> Div {
        let grid = self.grid.lock().unwrap();
        let rows = grid.rows;
        let cols = grid.cols;
        let data = &grid.data;

        let mut children = Vec::new();
        for i in 0..rows {
            let mut line_children = Vec::new();
            for j in 0..cols {
                let cell = &data[i * cols + j];
                let bg = match &cell.background {
                    Some(c) => self.color_to_hsla(c),
                    None => self.theme.background,
                };
                let fg = match &cell.foreground {
                    Some(c) => self.color_to_hsla(c),
                    None => self.theme.foreground,
                };

                let ch = if cell.len > 0 {
                    String::from_utf8_lossy(&cell.chars[..cell.len]).to_string()
                } else {
                    " ".to_string()
                };

                line_children.push(
                    gpui::div()
                        .w(px(8.0)).h(px(12.0))
                        .bg(bg).text_color(fg)
                        .text_size(px(self.font_size))
                        .child(ch)
                );
            }
            children.push(
                gpui::div()
                    .flex().flex_wrap()
                    .w(px(cols as f32 * 8.0))
                    .child(
                        gpui::div()
                            .flex().flex_wrap()
                            .children(line_children)
                    )
            );
        }
        drop(grid);

        gpui::div()
            .flex().flex_col()
            .w(px(cols as f32 * 8.0))
            .h(px(rows as f32 * 12.0))
            .children(children)
    }
}

impl Render for TerminalView {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let width = px(self.cols as f32 * 8.0);
        let height = px(self.rows as f32 * 12.0);

        gpui::div()
            .w(width).h(height)
            .bg(self.theme.background)
            .border_1().border_color(self.theme.border)
            .flex().flex_col()
            .overflow_hidden()
            .child(self.render_lines())
    }
}
