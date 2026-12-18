//! One row-to-row piece of an arrow.

/// From slot `upper` (a row) to slot `lower` (the next row); a piece of
/// arrow `edge`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Segment {
    pub(crate) upper: usize,
    pub(crate) lower: usize,
    pub(crate) edge: usize,
    /// The arrow ends at the lower slot's node with a head (`▼`).
    pub(crate) head_down: bool,
    /// The arrow ends at the upper slot's node with a head (`▲`): it goes up.
    pub(crate) head_up: bool,
    /// The piece touches the arrow's end node (where its label goes).
    pub(crate) at_end: bool,
    /// The arrow goes up (it closes a cycle); its pieces join boxes off centre.
    pub(crate) reversed: bool,
}
