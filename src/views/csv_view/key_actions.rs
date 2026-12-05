//! The actions of class `csv` and their default keys.
//!
//! This table is the only path from a key to table behavior: keys are looked
//! up in the live `csv` bindings, which name these actions.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use super::nav::{
    ensure_col_visible, handle_jump_bottom, handle_jump_top, handle_nav_down, handle_nav_left, handle_nav_right,
    handle_nav_up, handle_page,
};
use super::numeric_scale::key_to_unit;
use super::row_ops;
use super::CsvView;
use crate::commands::CM_COMMAND_MODE;
use crate::keymap::{ClassKeys, KeyDispatch};

type Run = fn(&mut CsvView);

/// (name, help, run). Actions that change the table are refused in `:select`.
const ACTIONS: &[(&str, &str, Run)] = &[
    ("down", "Move down a row", handle_nav_down),
    ("up", "Move up a row", handle_nav_up),
    ("right", "Move right a column", handle_nav_right),
    ("left", "Move left a column", handle_nav_left),
    ("top", "Go to the first row", handle_jump_top),
    ("bottom", "Go to the last row", handle_jump_bottom),
    ("page-down", "Move down a page", |v| handle_page(v, KeyCode::PageDown)),
    ("page-up", "Move up a page", |v| handle_page(v, KeyCode::PageUp)),
    ("first-column", "Go to the first column", first_column),
    ("last-column", "Go to the last column", last_column),
    ("select-down", "Extend the row selection down", select_down),
    ("select-up", "Extend the row selection up", select_up),
    ("edit-cell", "Edit the current cell", CsvView::start_edit),
    (
        "sort",
        "Sort by the current column (again: reverse)",
        row_ops::handle_sort,
    ),
    ("filter", "Filter the current column", CsvView::start_filter_edit),
    (
        "clear-filter",
        "Clear the filter of the current column",
        clear_col_filter,
    ),
    ("clear-filters", "Clear all filters", clear_all_filters),
    ("add-row", "Add a row below", row_ops::handle_add_row),
    (
        "delete-row",
        "Delete the row (or the selected rows)",
        row_ops::handle_delete_row,
    ),
    ("visual", "Start or end a row selection", row_ops::handle_toggle_visual),
    ("yank", "Copy the row (or the selected rows)", row_ops::handle_yank),
    ("paste", "Paste copied rows below", row_ops::handle_paste),
    ("undo", "Undo the last change", CsvView::apply_undo),
    ("redo", "Redo the last undone change", CsvView::apply_redo),
    ("command-line", "Open the M-x command line", |v| {
        v.group.put_command(CM_COMMAND_MODE, None)
    }),
    ("scale-kilo", "Numeric column: show in thousands (k)", |v| scale(v, 'k')),
    ("scale-kibi", "Numeric column: show in KiB (1024)", |v| scale(v, 'K')),
    ("scale-mega", "Numeric column: show in millions (M)", |v| scale(v, 'm')),
    ("scale-mebi", "Numeric column: show in MiB", |v| scale(v, 'M')),
    ("scale-giga", "Numeric column: show in billions (G)", |v| scale(v, 'g')),
    ("scale-gibi", "Numeric column: show in GiB", |v| scale(v, 'G')),
    ("scale-tera", "Numeric column: show in trillions (T)", |v| scale(v, 't')),
    ("scale-tebi", "Numeric column: show in TiB", |v| scale(v, 'T')),
    ("scale-peta", "Numeric column: show in 10^15 (P)", |v| scale(v, 'p')),
    ("scale-pebi", "Numeric column: show in PiB", |v| scale(v, 'P')),
    ("scale-exa", "Numeric column: show in 10^18 (E)", |v| scale(v, 'e')),
    ("scale-exbi", "Numeric column: show in EiB", |v| scale(v, 'E')),
    ("scale-direction", "Numeric column: scale up or down", scale_direction),
];

/// Esc is separate: it ends a selection, or is left to the parent.
const CANCEL: (&str, &str) = ("cancel", "End the row selection");

/// Actions refused while a `:select` result is shown (it is read-only).
const EDITS: &[&str] = &["edit-cell", "add-row", "delete-row", "paste", "undo", "redo"];

const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("j", "down"),
    ("Down", "down"),
    ("k", "up"),
    ("Up", "up"),
    ("l", "right"),
    ("Right", "right"),
    ("h", "left"),
    ("Left", "left"),
    ("g", "top"),
    ("G", "bottom"),
    ("PageDown", "page-down"),
    ("PageUp", "page-up"),
    ("0", "first-column"),
    ("$", "last-column"),
    ("J", "select-down"),
    ("S-Down", "select-down"),
    ("K", "select-up"),
    ("S-Up", "select-up"),
    ("Enter", "edit-cell"),
    ("s", "sort"),
    ("f", "filter"),
    ("F", "clear-filter"),
    ("C-f", "clear-filters"),
    ("a", "add-row"),
    ("d", "delete-row"),
    ("v", "visual"),
    ("y", "yank"),
    ("p", "paste"),
    ("u", "undo"),
    ("C-r", "redo"),
    (":", "command-line"),
    ("C-k", "scale-kilo"),
    ("C-K", "scale-kibi"),
    ("m", "scale-mega"),
    ("M", "scale-mebi"),
    ("t", "scale-tera"),
    ("T", "scale-tebi"),
    ("e", "scale-exa"),
    ("E", "scale-exbi"),
    ("-", "scale-direction"),
    ("Esc", "cancel"),
];

impl KeyBound for CsvView {
    fn binding_class() -> &'static str {
        "csv"
    }

    fn actions() -> Vec<ActionMeta> {
        let all = ACTIONS.iter().map(|(name, help, _)| (*name, *help)).chain([CANCEL]);
        all.map(|(name, help)| ActionMeta::new(name, help)).collect()
    }

    fn default_keys() -> &'static [(&'static str, &'static str)] {
        DEFAULT_KEYS
    }

    fn run_action(&mut self, action: &str) -> HandleResult {
        if action == CANCEL.0 {
            return self.cancel_visual();
        }
        let Some((_, _, run)) = ACTIONS.iter().find(|(name, _, _)| *name == action) else {
            return HandleResult::Ignored;
        };
        if EDITS.contains(&action) && self.refuse_in_query() {
            return HandleResult::Consumed;
        }
        run(self);
        self.group.mark_dirty();
        HandleResult::Consumed
    }
}

impl KeyDispatch for CsvView {
    fn class_keys(&mut self) -> &mut ClassKeys {
        &mut self.keys
    }

    fn run_bound_action(&mut self, name: &str, _arg: Option<u16>) -> HandleResult {
        self.run_action(name)
    }

    fn put(&mut self, id: CommandId, data: Option<Box<dyn Any + Send>>) {
        self.group.put_command(id, data);
    }
}

impl CsvView {
    fn cancel_visual(&mut self) -> HandleResult {
        if self.visual_anchor.take().is_none() {
            return HandleResult::Ignored;
        }
        self.group.mark_dirty();
        HandleResult::Consumed
    }
}

fn first_column(view: &mut CsvView) {
    view.cursor_col = 0;
    ensure_col_visible(view);
}

fn last_column(view: &mut CsvView) {
    view.cursor_col = view.ncols().saturating_sub(1);
    ensure_col_visible(view);
}

fn select_down(view: &mut CsvView) {
    row_ops::start_visual_if_needed(view);
    handle_nav_down(view);
}

fn select_up(view: &mut CsvView) {
    row_ops::start_visual_if_needed(view);
    handle_nav_up(view);
}

fn clear_all_filters(view: &mut CsvView) {
    for f in &mut view.filters {
        f.clear();
    }
    view.refilter();
}

fn clear_col_filter(view: &mut CsvView) {
    if let Some(f) = view.filters.get_mut(view.cursor_col) {
        f.clear();
        view.refilter();
    }
}

fn scale(view: &mut CsvView, ch: char) {
    if !view.is_numeric_col() {
        return;
    }
    if let (Some(unit), Some(scale)) = (key_to_unit(ch), view.col_scales.get_mut(view.cursor_col)) {
        scale.toggle_unit(unit);
    }
}

fn scale_direction(view: &mut CsvView) {
    if !view.is_numeric_col() {
        return;
    }
    if let Some(scale) = view.col_scales.get_mut(view.cursor_col) {
        scale.toggle_direction();
    }
}
