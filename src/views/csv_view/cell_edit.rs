//! Editing a cell or a column filter in place: an InputLine child over the
//! cursor cell, committed or cancelled through the view's child sink.

use std::sync::Arc;

use txv_core::commands::CM_OK;
use txv_core::palette::{palette, DerivedPalette, Palette, StyleId};
use txv_core::prelude::*;
use txv_widgets::InputLine;

use super::CsvView;

impl CsvView {
    pub(crate) fn is_editing(&self) -> bool {
        self.editing_row.is_some()
    }

    pub(crate) fn start_edit(&mut self) {
        if self.visible_rows.is_empty() {
            return;
        }
        self.cursor_row = self.cursor_row.min(self.visible_rows.len() - 1);
        let Some(&data_idx) = self.visible_rows.get(self.cursor_row) else {
            return;
        };
        if data_idx >= self.rows.len() {
            return;
        }
        let current = self.rows[data_idx].get(self.cursor_col).cloned().unwrap_or_default();
        self.editing_filter = false;
        self.insert_input_line(&current);
    }

    pub(crate) fn start_filter_edit(&mut self) {
        let text = self.filters.get(self.cursor_col).cloned().unwrap_or_default();
        self.editing_filter = true;
        self.insert_input_line(&text);
    }

    fn insert_input_line(&mut self, text: &str) {
        let mut input = InputLine::new().with_command(CM_OK).with_constrained();
        input.set_text(text);
        input.select_all();
        let pal = self.edit_palette();
        let sink = self.child_sink.clone();
        self.group.insert(Box::new(input));
        self.group.set_focused_index(0);
        if let Some(child) = self.group.child_mut(0) {
            child.set_sink(sink);
            child.set_palette(pal);
            child.select();
        }
        self.editing_row = Some(self.cursor_row);
        self.layout_input_child();
        self.group.mark_dirty();
    }

    pub(crate) fn cancel_edit(&mut self) {
        if self.group.child_count() > 0 {
            self.group.remove(0);
        }
        self.editing_row = None;
        self.editing_filter = false;
        self.group.mark_dirty();
    }

    /// Position the InputLine child at the cursor cell.
    pub(crate) fn layout_input_child(&mut self) {
        if self.group.child_count() == 0 {
            return;
        }
        let header_offset: u16 = if self.headers.is_some() {
            1
        } else {
            0
        };
        let row = self.editing_row.unwrap_or(0);
        let screen_row = (row.saturating_sub(self.scroll_row)) as u16 + header_offset;
        let mut cx: u16 = 0;
        for (col_idx, &width) in self.col_widths.iter().enumerate() {
            if col_idx < self.scroll_col {
                continue;
            }
            if col_idx == self.cursor_col {
                break;
            }
            cx += width + 1;
        }
        let col_w = self.col_widths.get(self.cursor_col).copied().unwrap_or(10);
        self.group.set_child_bounds(0, Rect::new(cx, screen_row, col_w, 1));
    }

    fn edit_palette(&self) -> Arc<dyn Palette> {
        let base = palette();
        let cursor_style = base.style(StyleId::CursorFocused);
        Arc::new(DerivedPalette::new(base).with_override(StyleId::Text, cursor_style))
    }
}
