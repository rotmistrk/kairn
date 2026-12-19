//! Where a piece of arrow leaves the upper row.

use super::edge::LineStyle;
use super::mark::Mark;

/// Column, the arrow's style, and the mark and text when the arrow ends
/// here. `node`: it leaves a box (else a pass line); `drop`: rows between
/// the box's bottom and the bottom of its row.
#[derive(Debug, Clone)]
pub(super) struct Upper {
    /// The slot the piece leaves.
    pub(super) slot: usize,
    pub(super) x: usize,
    pub(super) style: LineStyle,
    pub(super) node: bool,
    pub(super) drop: usize,
    pub(super) mark: Mark,
    pub(super) label: String,
}
