//! One row-to-row piece of an arrow.

/// From slot `upper` (a row) to slot `lower` (the next row); the piece of
/// arrow `edge`. `last`: it ends at the arrow's node (an arrow head).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment {
    pub(crate) upper: usize,
    pub(crate) lower: usize,
    pub(crate) edge: usize,
    pub(crate) last: bool,
}
