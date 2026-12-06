//! CsvView — tabular view for CSV/TSV files.

mod cell_edit;
mod draw;
mod export;
mod format;
pub(crate) mod handle;
mod key_actions;
mod nav;
pub(crate) mod numeric_scale;
mod query_mode;
pub(crate) mod row_ops;
mod saved_table;
mod undo;

use std::fs;
use std::path::{Path, PathBuf};

use txv_core::clipboard_ring::ClipboardHandle;
use txv_core::keymap::KeyBound;
use txv_core::prelude::*;

use crate::commands::CM_SAVE;
use crate::csv_parse::{self, ColType, CsvData, CsvPrelude};
use crate::keymap::{ClassKeys, SharedBindings};
use crate::undo_stack::UndoStack;
use crate::views::save_report::save_report;
use undo::CsvSnapshot;

/// Tabular view for CSV/TSV files.
pub struct CsvView {
    pub(crate) group: GroupState,
    pub(crate) path: PathBuf,
    /// Leading `#` lines of the file, written back on save.
    pub(crate) prelude: CsvPrelude,
    pub(crate) delimiter: char,
    pub(crate) headers: Option<Vec<String>>,
    pub(crate) rows: Vec<Vec<String>>,
    pub(crate) col_widths: Vec<u16>,
    pub(crate) col_types: Vec<ColType>,
    pub(crate) cursor_row: usize,
    pub(crate) cursor_col: usize,
    pub(crate) scroll_row: usize,
    pub(crate) scroll_col: usize,
    pub(crate) sort_col: Option<usize>,
    pub(crate) sort_asc: bool,
    pub(crate) filters: Vec<String>,
    pub(crate) visible_rows: Vec<usize>,
    pub(crate) editing_row: Option<usize>,
    /// True when editing a filter, false when editing a cell.
    pub(crate) editing_filter: bool,
    pub(crate) dirty: bool,
    pub(crate) display_title: String,
    pub(crate) child_sink: EventSink,
    /// Visual selection anchor (visible row index). None = not in visual mode.
    pub(crate) visual_anchor: Option<usize>,
    /// Yanked rows (internal buffer for copy/paste).
    pub(crate) yanked_rows: Vec<Vec<String>>,
    /// Clipboard handle (shared with app).
    pub(crate) clipboard: Option<ClipboardHandle>,
    /// Per-column numeric display scale.
    pub(crate) col_scales: Vec<numeric_scale::NumericScale>,
    /// Table data before each change, for u / Ctrl-R.
    pub(crate) undo_stack: UndoStack<CsvSnapshot>,
    /// The table `:select` replaced with a query result.
    before_query: Option<saved_table::SavedTable>,
    /// The live `csv` key bindings.
    pub(crate) keys: ClassKeys,
}

impl CsvView {
    /// `undo_budget`: bytes of undo history kept (setting `undo.memory-mb`);
    /// `bindings`: the application's key bindings (class `csv`).
    pub fn new(path: &Path, text: &str, undo_budget: usize, bindings: SharedBindings) -> Self {
        let keys = ClassKeys::new(Self::binding_class(), bindings);
        Self::from_data(path, csv_parse::parse_csv(text), undo_budget, keys)
    }

    /// A view of parsed `data`: cursor at the top, nothing sorted or filtered.
    fn from_data(path: &Path, data: CsvData, undo_budget: usize, keys: ClassKeys) -> Self {
        let ncols = column_count(data.headers.as_deref(), &data.rows);
        let col_widths = format::compute_col_widths(&data.headers, &data.rows, ncols);
        let visible_rows: Vec<usize> = (0..data.rows.len()).collect();
        Self {
            group: GroupState::default(),
            path: path.to_path_buf(),
            prelude: data.prelude,
            display_title: file_title(path),
            delimiter: data.delimiter,
            headers: data.headers,
            rows: data.rows,
            col_widths,
            col_types: data.col_types,
            cursor_row: 0,
            cursor_col: 0,
            scroll_row: 0,
            scroll_col: 0,
            sort_col: None,
            sort_asc: true,
            filters: vec![String::new(); ncols],
            visible_rows,
            editing_row: None,
            editing_filter: false,
            dirty: false,
            child_sink: EventSink::new(),
            visual_anchor: None,
            yanked_rows: Vec::new(),
            clipboard: None,
            col_scales: vec![numeric_scale::NumericScale::default(); ncols],
            undo_stack: UndoStack::new(undo_budget),
            before_query: None,
            keys,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn set_clipboard(&mut self, clipboard: ClipboardHandle) {
        self.clipboard = Some(clipboard);
    }

    pub(crate) fn ncols(&self) -> usize {
        self.col_widths.len()
    }

    pub(crate) fn is_numeric_col(&self) -> bool {
        matches!(self.col_types.get(self.cursor_col), Some(ColType::Numeric { .. }))
    }

    pub(crate) fn refilter(&mut self) {
        self.visible_rows = (0..self.rows.len())
            .filter(|&i| {
                self.filters.iter().enumerate().all(|(col, f)| {
                    if f.is_empty() {
                        return true;
                    }
                    let val = self.rows[i].get(col).map(|s| s.as_str()).unwrap_or("");
                    val.to_lowercase().contains(&f.to_lowercase())
                })
            })
            .collect();
    }

    pub(crate) fn save(&mut self) -> Result<(), String> {
        if self.in_query() {
            return Err(self.read_only_error());
        }
        let text = csv_parse::serialize(&self.prelude, self.headers.as_deref(), &self.rows, self.delimiter);
        fs::write(&self.path, text).map_err(|e| e.to_string())?;
        self.dirty = false;
        Ok(())
    }

    /// `:w`: write the file and report it in the status bar.
    fn handle_save(&mut self) -> HandleResult {
        let result = self.save();
        let msg = save_report("csv", &self.path, &result);
        self.group
            .put_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
        self.group.mark_dirty();
        HandleResult::Consumed
    }

    /// Returns (start, end) inclusive range of selected visible rows.
    pub(crate) fn visual_range(&self) -> Option<(usize, usize)> {
        let anchor = self.visual_anchor?;
        let a = anchor.min(self.cursor_row);
        let b = anchor.max(self.cursor_row);
        Some((a, b))
    }
}

impl View for CsvView {
    delegate_group_state!(group, override { title, draw, handle, set_bounds, cursor, select, unselect });

    fn title(&self) -> &str {
        &self.display_title
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn can_close(&self) -> CloseResult {
        if self.has_unsaved() {
            return CloseResult::Denied("unsaved changes".to_string());
        }
        CloseResult::Ok
    }

    fn set_bounds(&mut self, r: Rect) {
        if self.group.bounds() != r {
            self.cancel_edit();
        }
        self.group.set_bounds(r);
        self.layout_input_child();
    }

    fn select(&mut self) {
        self.group.set_focused(true);
        self.group.mark_dirty();
        self.keys.focused();
    }

    fn unselect(&mut self) {
        self.group.set_focused(false);
        self.group.mark_dirty();
        self.keys.unfocused();
    }

    fn cursor(&self) -> Option<txv_core::cursor::CursorRequest> {
        if self.is_editing() {
            return self.group.cursor();
        }
        None
    }

    fn draw(&mut self) {
        draw::draw_csv_view(self);
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        // `:w` sends CM_SAVE to the focused view.
        if let Event::Command {
            id: CM_SAVE,
            broadcast: false,
            ..
        } = event
        {
            return self.handle_save();
        }
        if self.is_editing() {
            let _result = self.group.dispatch(event);
            handle::drain_csv_commands(self);
            self.group.mark_dirty();
            return HandleResult::Consumed;
        }
        handle::handle_csv_event(self, event)
    }
}

/// Columns shown: the header's names, or the first row's fields.
fn column_count(headers: Option<&[String]>, rows: &[Vec<String>]) -> usize {
    headers.map_or_else(|| rows.first().map_or(0, |r| r.len()), |h| h.len())
}

pub(super) fn file_title(path: &Path) -> String {
    path.file_name()
        .map(|f| f.to_string_lossy().to_string())
        .unwrap_or_else(|| "csv".into())
}
