//! The two ends of an arrow.

/// The end at the node an arrow comes from, or the one it goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    From,
    To,
}
