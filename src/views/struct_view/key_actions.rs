//! The actions of class `struct` (JSON/JSONC/JSONL tree) and their keys.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use super::handle::{self, clipboard_ops, filter_ops, move_ops, ops};
use super::StructuredView;
use crate::commands::CM_COMMAND_PREFILL;
use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

const ACTIONS: &[ViewAction<StructuredView>] = &[
    ("down", "Move down a node", handle::move_down),
    ("up", "Move up a node", handle::move_up),
    ("top", "Go to the first node", handle::jump_top),
    ("bottom", "Go to the last node", handle::jump_bottom),
    ("page-down", "Move down a page", |v| page(v, KeyCode::PageDown)),
    ("page-up", "Move up a page", |v| page(v, KeyCode::PageUp)),
    ("expand", "Expand or collapse the node", handle::expand),
    (
        "collapse",
        "Collapse the node, or go to its parent",
        handle::collapse_or_parent,
    ),
    ("next-column", "Switch between key and value", handle::tab_focus),
    ("edit", "Edit the key or value", handle::enter),
    ("new-sibling", "New node after this one", ops::handle_new_sibling),
    ("new-child", "New child node", ops::handle_new_child),
    ("delete", "Delete the node", ops::handle_delete),
    ("clone", "Duplicate the node", ops::handle_clone),
    ("yank", "Copy the node", clipboard_ops::handle_yank),
    (
        "paste",
        "Paste the copied node after this one",
        clipboard_ops::handle_paste,
    ),
    ("cycle-type", "Cycle the value type", ops::handle_cycle_type),
    (
        "convert-container",
        "Toggle object / array",
        ops::handle_convert_container,
    ),
    ("swap-down", "Move the node down", move_ops::handle_swap_down),
    ("swap-up", "Move the node up", move_ops::handle_swap_up),
    ("promote", "Move the node out of its parent", move_ops::handle_promote),
    ("demote", "Move the node into the node above", move_ops::handle_demote),
    (
        "toggle-inline",
        "Show the container on one line or expanded",
        move_ops::handle_toggle_inline,
    ),
    ("sort", "Sort the children (again: reverse)", move_ops::handle_sort),
    (
        "sort-by-path",
        "Sort the children by a field path",
        move_ops::handle_sort_by_path_start,
    ),
    ("filter", "Filter the nodes", filter_ops::handle_filter_start),
    ("clear-filter", "Clear the filter", filter_ops::handle_filter_clear),
    ("undo", "Undo the last change", StructuredView::apply_undo),
    ("redo", "Redo the last undone change", StructuredView::apply_redo),
    ("command-line", "Open the M-x command line", |v| {
        v.group.put_command(CM_COMMAND_PREFILL, Some(Box::new(String::new())))
    }),
];

const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("j", "down"),
    ("Down", "down"),
    ("k", "up"),
    ("Up", "up"),
    ("g", "top"),
    ("G", "bottom"),
    ("PageDown", "page-down"),
    ("PageUp", "page-up"),
    ("Space", "expand"),
    ("l", "expand"),
    ("Right", "expand"),
    ("h", "collapse"),
    ("Left", "collapse"),
    ("Tab", "next-column"),
    ("Enter", "edit"),
    ("n", "new-sibling"),
    ("b", "new-child"),
    ("d", "delete"),
    ("c", "clone"),
    ("y", "yank"),
    ("p", "paste"),
    ("t", "cycle-type"),
    ("T", "convert-container"),
    ("J", "swap-down"),
    ("K", "swap-up"),
    ("H", "promote"),
    ("L", "demote"),
    ("!", "toggle-inline"),
    ("s", "sort"),
    ("S", "sort-by-path"),
    ("f", "filter"),
    ("F", "clear-filter"),
    ("u", "undo"),
    ("C-r", "redo"),
    (":", "command-line"),
];

/// PgUp/PgDn are the tree table's own paging.
fn page(view: &mut StructuredView, code: KeyCode) {
    view.inner_mut().handle(&Event::Key(KeyEvent::new(code, KeyMod::NONE)));
}

impl KeyBound for StructuredView {
    fn binding_class() -> &'static str {
        "struct"
    }

    fn actions() -> Vec<ActionMeta> {
        action_metas(ACTIONS)
    }

    fn default_keys() -> &'static [(&'static str, &'static str)] {
        DEFAULT_KEYS
    }

    fn run_action(&mut self, action: &str) -> HandleResult {
        run_view_action(ACTIONS, self, action)
    }
}

impl KeyDispatch for StructuredView {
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
