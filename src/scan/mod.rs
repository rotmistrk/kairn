//! Scan limits: which parts of a root kairn scans, and how far (R6).
//! Pure logic (`limits` canonicalizes roots; `help` is the `:help scan`
//! page); see `doc/f4-design/scan-limits.md`.

pub mod budget;
pub mod change;
pub mod config;
pub mod describe;
pub mod effective;
mod entry_match;
pub mod glob;
pub mod groups;
pub mod help;
pub mod layer;
pub mod limits;
pub mod parse;
pub mod pattern;
mod profiles;
pub mod rule;
pub mod state;
pub mod walk;
pub mod warning;

#[cfg(test)]
mod command_tests;
#[cfg(test)]
mod note_tests;
#[cfg(test)]
mod tests;
