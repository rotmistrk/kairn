//! An arrow as a statement writes it: `-->`, `-.->|text|`, `== text ==>`.

use crate::diagram::graph::edge::LineStyle;
use crate::diagram::graph::mark::Mark;

/// How the arrow looks and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub(crate) style: LineStyle,
    /// The mark at the arrow's end (none for `---`).
    pub(crate) mark: Mark,
    pub(crate) label: String,
    /// Columns of the arrow text, label included.
    pub(crate) cols: (usize, usize),
}
