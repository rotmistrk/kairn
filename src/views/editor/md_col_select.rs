//! ColSelect — the columns picked with Ctrl-V in a rendered table.

/// A column selection in the table whose header is at document line `first`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ColSelect {
    first: usize,
    anchor: usize,
    cursor: usize,
}

impl ColSelect {
    pub(crate) fn new(first: usize, column: usize) -> Self {
        Self {
            first,
            anchor: column,
            cursor: column,
        }
    }

    /// Document line of the table's header.
    pub(crate) fn first(&self) -> usize {
        self.first
    }

    pub(crate) fn cursor(&self) -> usize {
        self.cursor
    }

    /// First and last selected column.
    pub(crate) fn range(&self) -> (usize, usize) {
        (self.anchor.min(self.cursor), self.anchor.max(self.cursor))
    }

    pub(crate) fn with_cursor(self, cursor: usize) -> Self {
        Self { cursor, ..self }
    }

    /// Swap the two ends (`o`).
    pub(crate) fn swapped(self) -> Self {
        Self {
            anchor: self.cursor,
            cursor: self.anchor,
            ..self
        }
    }
}
