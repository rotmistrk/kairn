//! The `deps` fence: make-like rules, drawn as a dependency graph.
//!
//! ```text
//! app: main.o util.o
//!     link
//! main.o: main.c ; cc
//! ```
//!
//! Arrows go from a prerequisite to its target; the rule's command (the
//! first indented line, or the text after `;`) labels the rule's arrows.

pub mod parse;
pub mod rule;
