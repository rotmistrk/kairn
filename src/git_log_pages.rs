//! LogPages — how many commits the Log tab loads (settings `git.log-page`
//! and `git.log-more`).

/// Commits shown at first, and added by each "load more" (`m`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogPages {
    first: usize,
    more: usize,
}

impl LogPages {
    /// Both counts are at least 1.
    pub fn new(first: usize, more: usize) -> Self {
        Self {
            first: first.max(1),
            more: more.max(1),
        }
    }

    pub fn first(&self) -> usize {
        self.first
    }

    pub fn more(&self) -> usize {
        self.more
    }
}
