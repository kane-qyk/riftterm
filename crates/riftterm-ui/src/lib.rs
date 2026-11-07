//! `riftterm-ui` — the GPUI layer for riftterm (product NetLite).
//!
//! This crate is the *only* place that may depend on GPUI (per the crate
//! layout in CLAUDE.md). It wraps the GPUI-free [`riftterm_terminal`] core in
//! a `TerminalView` that maps a terminal `Grid` into glyphs each frame.
//!
//! Rendering strategy (see M3 notes in the plan): a custom text layout built
//! from per-cell [`gpui_kit::TextRun`]s, so each cell keeps its own
//! foreground/background color instead of relying on terminal SGR escapes.

pub mod terminal_view;

pub use terminal_view::TerminalView;
