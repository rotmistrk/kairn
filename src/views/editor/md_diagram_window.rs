//! Which part of a tall or wide diagram picture is on screen.

/// A picture is shown whole while it takes at most this share of the pane
/// (percent); a taller one shows a window of that height.
const FIT_PERCENT: usize = 80;
/// `j`/`k` and `h`/`l` move the window by this share of the pane.
const LINE_PERCENT: usize = 20;
/// PageUp/PageDown move it by this share.
const PAGE_PERCENT: usize = 60;

/// The window onto the picture of the block opened at line `block`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Window {
    block: usize,
    top: usize,
    left: usize,
}

/// A way to move the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Line,
    Page,
}

impl Window {
    pub fn at(block: usize, top: usize, left: usize) -> Self {
        Self { block, top, left }
    }

    pub fn block(&self) -> usize {
        self.block
    }
    pub fn top(&self) -> usize {
        self.top
    }
    pub fn left(&self) -> usize {
        self.left
    }

    /// Rows of a picture `rows` tall that are shown in a pane `pane` rows tall.
    pub fn visible_rows(rows: usize, pane: usize) -> usize {
        let limit = (pane * FIT_PERCENT / 100).max(3);
        rows.min(limit)
    }

    /// The largest `top` for a picture of `rows` rows in a pane of `pane` rows.
    pub fn max_top(rows: usize, pane: usize) -> usize {
        rows - Self::visible_rows(rows, pane)
    }

    /// Rows or columns `step` moves, in a pane `size` rows or columns big (at least 1).
    pub fn amount(step: Step, size: usize) -> usize {
        let percent = match step {
            Step::Line => LINE_PERCENT,
            Step::Page => PAGE_PERCENT,
        };
        (size * percent / 100).max(1)
    }

    /// Move down by `by` rows; false when it is at the end already (`max_top`).
    pub fn down(&mut self, by: usize, max_top: usize) -> bool {
        if self.top >= max_top {
            return false;
        }
        self.top = (self.top + by).min(max_top);
        true
    }

    /// Move up by `by` rows; false when it is at the top already.
    pub fn up(&mut self, by: usize) -> bool {
        if self.top == 0 {
            return false;
        }
        self.top = self.top.saturating_sub(by);
        true
    }

    /// Move sideways by `by` columns (negative: left), within `0..=max_left`.
    pub fn sideways(&mut self, by: isize, max_left: usize) {
        let moved = self.left.saturating_add_signed(by);
        self.left = moved.min(max_left);
    }
}

#[cfg(test)]
#[path = "md_diagram_window_tests.rs"]
mod tests;
