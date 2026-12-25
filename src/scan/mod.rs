//! Scan limits: which parts of a root kairn scans, and how far (R6).
//! Pure logic, no I/O; see `doc/f4-design/scan-limits.md`.

pub mod change;
pub mod config;
pub mod effective;
mod entry_match;
pub mod glob;
pub mod groups;
pub mod layer;
pub mod pattern;
mod profiles;
pub mod rule;

#[cfg(test)]
mod tests;
