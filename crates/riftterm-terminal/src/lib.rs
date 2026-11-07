//! `riftterm-terminal` — GPUI-free terminal emulation core.
//!
//! This crate owns everything the VT parser does not: the [`Terminal`] state
//! machine and the [`Grid`] model that a renderer consumes. It has no dependency
//! on GPUI so it can be unit tested in isolation (see `terminal.rs`).
//!
//! Pipeline: host pipes bytes into [`Terminal::feed`] → polls [`Terminal::visible_grid`]
//! each frame → the GPUI view maps [`Grid`] cells into drawn glyphs.

mod grid;
mod terminal;

pub use grid::{Attributes, Color, Grid, GridCell};
pub use terminal::Terminal;
