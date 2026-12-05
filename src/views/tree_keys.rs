//! The actions of class `tree` and their default keys.
//!
//! Keys reach the tree only through the live `tree` bindings; while the
//! filter (`/`) is open, typed keys are the filter text.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use super::FileTreeView;
use crate::commands::CM_COMMAND_PREFILL;
use crate::keymap::{ClassKeys, KeyDispatch};

/// (name, help).
const ACTIONS: &[(&str, &str)] = &[
    ("up", "Move up a row"),
    ("down", "Move down a row"),
    ("open", "Expand a directory, or open the file"),
    ("open-focus", "Expand a directory, or open the file and focus it"),
    ("collapse", "Collapse a directory, or go to its parent"),
    ("top", "Go to the first row"),
    ("bottom", "Go to the last row"),
    ("page-down", "Move down a page"),
    ("page-up", "Move up a page"),
    ("filter", "Filter the tree by typing (Esc ends)"),
    ("new-file", "New file in this directory (M-x new-file, prefilled)"),
    ("new-dir", "New directory here (M-x new-dir, prefilled)"),
    ("delete", "Delete the file or directory (M-x delete-file, prefilled)"),
    ("rename", "Rename or move it (M-x rename-file, prefilled)"),
    ("copy", "Copy it (M-x copy-file, prefilled)"),
    ("mark", "Mark or unmark it for a bulk move or copy"),
    ("unmark-all", "Clear all marks"),
    ("move-marked", "Move the marked files here"),
    ("copy-marked", "Copy the marked files here"),
];

/// `M-f` is the file-operations prefix; `ƒ` is Option-f on macOS.
const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("Up", "up"),
    ("k", "up"),
    ("Down", "down"),
    ("j", "down"),
    ("Enter", "open"),
    ("Right", "open-focus"),
    ("Left", "collapse"),
    ("Home", "top"),
    ("End", "bottom"),
    ("PageDown", "page-down"),
    ("PageUp", "page-up"),
    ("/", "filter"),
    ("M-f n", "new-file"),
    ("M-f N", "new-dir"),
    ("M-f d", "delete"),
    ("M-f r", "rename"),
    ("M-f c", "copy"),
    ("M-f m", "mark"),
    ("M-f u", "unmark-all"),
    ("M-f M", "move-marked"),
    ("M-f C", "copy-marked"),
    ("ƒ n", "new-file"),
    ("ƒ N", "new-dir"),
    ("ƒ d", "delete"),
    ("ƒ r", "rename"),
    ("ƒ c", "copy"),
    ("ƒ m", "mark"),
    ("ƒ u", "unmark-all"),
    ("ƒ M", "move-marked"),
    ("ƒ C", "copy-marked"),
];

impl KeyBound for FileTreeView {
    fn binding_class() -> &'static str {
        "tree"
    }

    fn actions() -> Vec<ActionMeta> {
        ACTIONS
            .iter()
            .map(|(name, help)| ActionMeta::new(*name, *help))
            .collect()
    }

    fn default_keys() -> &'static [(&'static str, &'static str)] {
        DEFAULT_KEYS
    }

    fn run_action(&mut self, action: &str) -> HandleResult {
        if self.run_motion(action) || self.handle_mark_action(action) {
            return HandleResult::Consumed;
        }
        if let Some(prefill) = self.dired_prefill(action) {
            self.inner
                .state_mut()
                .put_command(CM_COMMAND_PREFILL, Some(Box::new(prefill)));
            return HandleResult::Consumed;
        }
        let known = ACTIONS.iter().any(|(name, _)| *name == action);
        if known {
            HandleResult::Consumed
        } else {
            HandleResult::Ignored
        }
    }
}

impl FileTreeView {
    /// Cursor motions, open/collapse and the filter. True if `action` is one.
    fn run_motion(&mut self, action: &str) -> bool {
        self.last_key_was_right = action == "open-focus";
        match action {
            "up" => self.inner.move_up(),
            "down" => self.inner.move_down(),
            "open" | "open-focus" => self.inner.expand_or_open(),
            "collapse" => self.inner.collapse_or_parent(),
            "top" => self.inner.jump_top(),
            "bottom" => self.inner.jump_bottom(),
            "page-down" => self.inner.page_down(),
            "page-up" => self.inner.page_up(),
            "filter" => self.start_filter(),
            _ => return false,
        }
        true
    }

    fn start_filter(&mut self) {
        self.filter_active = true;
        self.inner.data_mut().ensure_all_loaded();
        self.inner.mark_dirty();
    }
}

impl KeyDispatch for FileTreeView {
    fn class_keys(&mut self) -> &mut ClassKeys {
        &mut self.keys
    }

    fn run_bound_action(&mut self, name: &str, _arg: Option<u16>) -> HandleResult {
        self.run_action(name)
    }

    fn put(&mut self, id: CommandId, data: Option<Box<dyn Any + Send>>) {
        self.inner.state_mut().put_command(id, data);
    }
}
