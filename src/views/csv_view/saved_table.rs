//! SavedTable — the table a query result replaced, kept to bring it back.

use std::mem::take;

use super::numeric_scale::NumericScale;
use super::CsvView;
use crate::csv_parse::ColType;

/// Everything of the view that `:select` swaps for the result.
pub(super) struct SavedTable {
    headers: Option<Vec<String>>,
    rows: Vec<Vec<String>>,
    col_widths: Vec<u16>,
    col_types: Vec<ColType>,
    filters: Vec<String>,
    col_scales: Vec<NumericScale>,
    visible_rows: Vec<usize>,
    cursor: (usize, usize),
    scroll: (usize, usize),
    sort: (Option<usize>, bool),
    dirty: bool,
    title: String,
}

impl SavedTable {
    /// Move the view's table out, leaving empty data behind.
    pub(super) fn take(view: &mut CsvView) -> Self {
        Self {
            headers: view.headers.take(),
            rows: take(&mut view.rows),
            col_widths: take(&mut view.col_widths),
            col_types: take(&mut view.col_types),
            filters: take(&mut view.filters),
            col_scales: take(&mut view.col_scales),
            visible_rows: take(&mut view.visible_rows),
            cursor: (view.cursor_row, view.cursor_col),
            scroll: (view.scroll_row, view.scroll_col),
            sort: (view.sort_col, view.sort_asc),
            dirty: view.dirty,
            title: take(&mut view.display_title),
        }
    }

    /// Put the table back into the view.
    pub(super) fn restore(self, view: &mut CsvView) {
        view.headers = self.headers;
        view.rows = self.rows;
        view.col_widths = self.col_widths;
        view.col_types = self.col_types;
        view.filters = self.filters;
        view.col_scales = self.col_scales;
        view.visible_rows = self.visible_rows;
        (view.cursor_row, view.cursor_col) = self.cursor;
        (view.scroll_row, view.scroll_col) = self.scroll;
        (view.sort_col, view.sort_asc) = self.sort;
        view.dirty = self.dirty;
        view.display_title = self.title;
        view.visual_anchor = None;
    }

    pub(super) fn headers(&self) -> &[String] {
        self.headers.as_deref().unwrap_or(&[])
    }

    pub(super) fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }

    /// True when the table that was replaced has unsaved edits.
    pub(super) fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub(super) fn ncols(&self) -> usize {
        self.col_widths.len()
    }
}
