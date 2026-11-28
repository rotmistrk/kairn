//! CellRow — one screen row of a cell, padded to the column width.

/// The characters of a cell row, exactly as wide as its column, and where
/// the continuation mark of a cut word sits (the last column).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellRow {
    chars: Vec<char>,
    mark_at: Option<usize>,
}

impl CellRow {
    pub fn new(chars: Vec<char>, mark_at: Option<usize>) -> Self {
        Self { chars, mark_at }
    }

    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    /// Index in `chars` of the continuation mark, if the row has one.
    pub fn mark_at(&self) -> Option<usize> {
        self.mark_at
    }
}
