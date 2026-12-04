//! `:select` on a CSV view: the table is replaced by the query's result,
//! read-only, until `:noselect`.

use txv_core::event::{KeyCode, KeyEvent};
use txv_core::message::Message;

use super::format::compute_col_widths;
use super::numeric_scale::NumericScale;
use super::saved_table::SavedTable;
use super::CsvView;
use crate::csv_parse::detect_col_types;
use crate::query::run_query;

const READ_ONLY: &str = "Query results are read-only (:w FILE writes one, :noselect brings the table back)";

impl CsvView {
    /// True while the view shows a query result.
    pub(crate) fn in_query(&self) -> bool {
        self.before_query.is_some()
    }

    /// True when the file's table has edits not written to it, even while a
    /// query result hides that table.
    pub(crate) fn has_unsaved(&self) -> bool {
        self.dirty || self.before_query.as_ref().is_some_and(SavedTable::is_dirty)
    }

    /// Save the file's table (leaving a query result first, since a result
    /// is never written).
    pub(crate) fn save_table(&mut self) -> Result<(), String> {
        self.end_select();
        self.save()
    }

    /// Forget unsaved edits (the tab is closing without saving).
    pub(crate) fn discard_edits(&mut self) {
        self.end_select();
        self.dirty = false;
    }

    /// Replace the table by the result of `query`, run over the whole
    /// table. The answer is what to tell the user.
    /// `command_offset` is how many characters of the typed command line
    /// come before the query, so an error can name both columns.
    pub(crate) fn run_select(&mut self, query: &str, command_offset: usize) -> Result<String, String> {
        let result = {
            let (headers, rows, ncols) = match &self.before_query {
                Some(saved) => (saved.headers().to_vec(), saved.rows(), saved.ncols()),
                None => (self.headers.clone().unwrap_or_default(), &self.rows[..], self.ncols()),
            };
            run_query(query, &headers, ncols, rows).map_err(|e| {
                let col = e.pos() + 1;
                format!(
                    "{} (query col {col}, command col {})",
                    e.message(),
                    col + command_offset
                )
            })?
        };
        let note = match result.bad_times() {
            0 => String::new(),
            n => format!("; {n} cells are not times"),
        };
        let summary = format!("{} rows, {} columns{note}", result.rows().len(), result.headers().len());
        let (headers, rows) = result.into_parts();
        self.show_result(headers, rows);
        Ok(summary)
    }

    /// Bring the table back. False when no query result was shown.
    pub(crate) fn end_select(&mut self) -> bool {
        let Some(saved) = self.before_query.take() else {
            return false;
        };
        saved.restore(self);
        self.group.mark_dirty();
        true
    }

    fn show_result(&mut self, headers: Vec<String>, rows: Vec<Vec<String>>) {
        let title = format!("query:{}", super::file_title(&self.path));
        if self.before_query.is_none() {
            self.before_query = Some(SavedTable::take(self));
        }
        let ncols = headers.len();
        self.col_types = detect_col_types(&rows, false);
        self.headers = Some(headers);
        self.rows = rows;
        self.col_widths = compute_col_widths(&self.headers, &self.rows, ncols);
        self.filters = vec![String::new(); ncols];
        self.col_scales = vec![NumericScale::default(); ncols];
        self.visible_rows = (0..self.rows.len()).collect();
        self.cursor_row = 0;
        self.cursor_col = 0;
        self.scroll_row = 0;
        self.scroll_col = 0;
        self.sort_col = None;
        self.sort_asc = true;
        self.visual_anchor = None;
        self.dirty = false;
        self.display_title = title;
        self.group.mark_dirty();
    }

    /// Keys that would change the data: refused while a result is shown.
    pub(crate) fn blocks_key(&mut self, key: &KeyEvent) -> bool {
        let edits = match key.code() {
            KeyCode::Enter => true,
            KeyCode::Char('r') => key.modifiers().ctrl(),
            KeyCode::Char('a' | 'd' | 'p' | 'u') => !key.modifiers().ctrl(),
            _ => false,
        };
        if !(edits && self.in_query()) {
            return false;
        }
        let msg = Message::warn("select", READ_ONLY);
        self.group
            .put_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
        true
    }

    /// The error for saving while a result is shown.
    pub(crate) fn read_only_error(&self) -> String {
        READ_ONLY.to_string()
    }
}
