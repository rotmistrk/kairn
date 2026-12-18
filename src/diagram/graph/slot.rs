//! A place in a row of a layered graph.

/// What fills a slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// Node `n` of the graph.
    Node(usize),
    /// A long arrow passing through this row.
    Pass,
}
