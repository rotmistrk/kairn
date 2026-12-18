//! The arrows between two rows that end in the same slot.

/// The arrows into one slot of the lower row.
pub(super) struct Group {
    pub(super) lower: usize,
    pub(super) lower_x: usize,
    pub(super) uppers: Vec<usize>,
    pub(super) span: (usize, usize),
    pub(super) track: Option<usize>,
    pub(super) head: bool,
    pub(super) label: String,
}
