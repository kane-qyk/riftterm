//! riftterm-terminal: 终端模拟器核心
//!
//! 不依赖 GPUI，纯 Rust 实现终端渲染逻辑。
//! 负责 VT 解析、屏幕缓冲区、光标、选择、滚动等。

pub mod parser;
pub mod screen;
pub mod grid;
pub mod selection;
pub mod scrollback;
pub mod renderer;
pub mod input;

pub use parser::VTParser;
pub use screen::Screen;
pub use grid::{Grid, Cell, CursorState, CellAttributes};
pub use selection::Selection;
pub use scrollback::ScrollbackBuffer;
pub use renderer::Renderer;
pub use input::InputHandler;
