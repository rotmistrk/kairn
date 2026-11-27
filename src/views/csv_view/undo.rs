//! CsvView data changes: undo/redo snapshots and what every change updates.
//!
//! A snapshot of the table data is saved before every change.
//!
//! Changes are cell edits, adding, deleting and pasting rows. Sorting and
//! filtering only change what is shown, so they are not undo steps.

use super::format::compute_col_widths;
use super::nav::ensure_visible;
use super::CsvView;

/// The table data a change can alter: header row and data rows.
pub(crate) type CsvSnapshot = (Option<Vec<String>>, Vec<Vec<String>>);

impl CsvView {
    fn snapshot(&self) -> CsvSnapshot {
        (self.headers.clone(), self.rows.clone())
    }

    /// Call before changing the table data.
    pub(crate) fn save_undo_point(&mut self) {
        let snapshot = self.snapshot();
        self.undo_stack.save_state(snapshot);
    }

    pub(crate) fn apply_undo(&mut self) {
        let current = self.snapshot();
        self.undo_stack.bookmark_current(current);
        if let Some(snapshot) = self.undo_stack.undo().cloned() {
            self.restore(snapshot);
        }
    }

    pub(crate) fn apply_redo(&mut self) {
        if let Some(snapshot) = self.undo_stack.redo().cloned() {
            self.restore(snapshot);
        }
    }

    /// Table data changed: mark it unsaved and size columns to the new contents.
    pub(crate) fn data_changed(&mut self) {
        self.dirty = true;
        let ncols = self.ncols();
        self.col_widths = compute_col_widths(&self.headers, &self.rows, ncols);
    }

    fn restore(&mut self, (headers, rows): CsvSnapshot) {
        self.headers = headers;
        self.rows = rows;
        self.data_changed();
        self.refilter();
        self.cursor_row = self.cursor_row.min(self.visible_rows.len().saturating_sub(1));
        ensure_visible(self);
        self.group.mark_dirty();
    }
}
