//! WrapRow — one screen row of a wrapped cell.

/// Drawn characters `start..end` form the row. The next row starts at
/// `next`: after the space the break replaced, or after a line break
/// character (so `end..next` is the skipped space or break). `broken` is
/// true when a word too long for the column was cut here; the row then
/// ends with a continuation mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrapRow {
    start: usize,
    end: usize,
    next: usize,
    broken: bool,
}

impl WrapRow {
    pub fn new(start: usize, end: usize, next: usize, broken: bool) -> Self {
        Self {
            start,
            end,
            next,
            broken,
        }
    }

    pub fn start(&self) -> usize {
        self.start
    }

    pub fn end(&self) -> usize {
        self.end
    }

    pub fn next(&self) -> usize {
        self.next
    }

    pub fn broken(&self) -> bool {
        self.broken
    }

    /// True when drawn character `idx` belongs to this row (including the
    /// skipped space or break after it).
    pub fn holds(&self, idx: usize) -> bool {
        idx >= self.start && idx < self.next.max(self.start + 1)
    }
}
