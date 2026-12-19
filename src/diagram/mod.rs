//! Text diagrams in fenced blocks of Markdown: parse (tolerant), lay out,
//! draw on a character canvas. Pure logic: no terminal, no editor.
//!
//! One module per diagram kind (`seq`: swim lanes / sequence diagrams); the
//! canvas, diagnostics and token spans are shared.

pub mod canvas;
pub mod cell;
pub mod class;
pub mod deps;
pub mod diagnostic;
pub mod er;
pub mod fence;
pub mod flow;
pub mod graph;
pub mod lang;
pub mod parsed;
pub mod picture;
pub mod route;
pub mod seq;
pub mod span;
pub mod width;

#[cfg(test)]
mod frames_check;
#[cfg(test)]
mod wide_tests;
