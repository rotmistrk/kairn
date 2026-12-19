//! The arrows between two rows that end at the same place below.

use super::gap_upper::Upper;
use super::mark::Mark;

/// The arrow pieces into one slot (at one column) of the lower row.
pub(super) struct Group {
    pub(super) lower: usize,
    pub(super) lower_x: usize,
    pub(super) uppers: Vec<Upper>,
    pub(super) span: (usize, usize),
    pub(super) track: Option<usize>,
    /// The mark of the arrows that end at the box below.
    pub(super) mark: Mark,
    /// The lower end is a box (else a pass line going on).
    pub(super) node: bool,
    /// Labels of the arrows that end here, joined.
    pub(super) label: String,
}

impl Group {
    pub(super) fn join_label(&mut self, label: &str) {
        if label.is_empty() || self.label.split(", ").any(|l| l == label) {
            return;
        }
        if !self.label.is_empty() {
            self.label.push_str(", ");
        }
        self.label.push_str(label);
    }
}
