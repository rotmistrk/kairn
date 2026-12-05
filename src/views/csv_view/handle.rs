//! Key handling for CsvView — navigation, sort, filter, edit, row ops.

use txv_core::prelude::*;

use super::nav::ensure_visible;
use super::CsvView;
use crate::keymap::KeyDispatch;

/// Keys go only through the live `csv` bindings (`key_actions.rs`).
pub fn handle_csv_event(view: &mut CsvView, event: &Event) -> HandleResult {
    let Event::Key(key) = event else {
        return HandleResult::Ignored;
    };
    view.dispatch_key(*key)
}

pub fn drain_csv_commands(view: &mut CsvView) {
    for ev in view.child_sink.drain() {
        let Event::Command { id, data, .. } = ev else {
            continue;
        };
        match id {
            CM_OK => {
                let text = data
                    .and_then(|d| d.downcast::<String>().ok())
                    .map(|s| *s)
                    .unwrap_or_default();
                if view.editing_filter {
                    commit_filter(view, &text);
                } else {
                    commit_cell(view, &text);
                }
                return;
            }
            CM_CANCEL => {
                view.cancel_edit();
                return;
            }
            _ => {}
        }
    }
}

fn commit_cell(view: &mut CsvView, text: &str) {
    if view.group.child_count() > 0 {
        view.group.remove(0);
    }
    let row = view.editing_row.take().unwrap_or(0);
    view.editing_filter = false;
    let Some(&data_idx) = view.visible_rows.get(row) else {
        return;
    };
    if data_idx >= view.rows.len() {
        return;
    }
    view.save_undo_point();
    while view.rows[data_idx].len() <= view.cursor_col {
        view.rows[data_idx].push(String::new());
    }
    view.rows[data_idx][view.cursor_col] = text.to_string();
    view.data_changed();
    if view.cursor_row + 1 < view.visible_rows.len() {
        view.cursor_row += 1;
        ensure_visible(view);
    }
    view.group.mark_dirty();
}

fn commit_filter(view: &mut CsvView, text: &str) {
    if view.group.child_count() > 0 {
        view.group.remove(0);
    }
    view.editing_row = None;
    view.editing_filter = false;
    if view.cursor_col < view.filters.len() {
        view.filters[view.cursor_col] = text.to_string();
    }
    view.refilter();
    view.cursor_row = 0;
    view.group.mark_dirty();
}
