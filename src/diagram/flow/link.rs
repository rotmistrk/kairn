//! An arrow as a statement writes it: `-->`, `-.->|text|`, `== text ==>`.

use crate::diagram::graph::edge::LineStyle;

/// How the arrow looks and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub(crate) style: LineStyle,
    pub(crate) head: bool,
    pub(crate) label: String,
    /// Columns of the arrow text, label included.
    pub(crate) cols: (usize, usize),
}
