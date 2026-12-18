//! Where a piece of arrow leaves the upper row.

use super::edge::LineStyle;

/// Column, the arrow's style, and its head and label when it ends here (an
/// arrow going up). `node`: it leaves a box (else a pass line).
#[derive(Debug, Clone)]
pub(super) struct Upper {
    /// The slot the piece leaves.
    pub(super) slot: usize,
    pub(super) x: usize,
    pub(super) style: LineStyle,
    pub(super) node: bool,
    pub(super) head: bool,
    pub(super) label: String,
}
