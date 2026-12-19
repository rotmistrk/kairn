//! One row-to-row piece of an arrow.

use super::end::End;

/// From slot `upper` (a row) to slot `lower` (the next row); a piece of
/// arrow `edge`. An end set means the piece touches that end's node there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment {
    pub(crate) upper: usize,
    pub(crate) lower: usize,
    pub(crate) edge: usize,
    pub(crate) upper_end: Option<End>,
    pub(crate) lower_end: Option<End>,
    /// The arrow goes up (it closes a cycle); its pieces join boxes off centre.
    pub(crate) reversed: bool,
}
