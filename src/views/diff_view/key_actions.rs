//! The actions of class `diff` (the diff view) and their default keys.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use super::DiffView;
use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

const ACTIONS: &[ViewAction<DiffView>] = &[
    ("down", "Next line", |v| v.move_cursor(1)),
    ("up", "Previous line", |v| v.move_cursor(-1)),
    ("top", "Go to the first line", DiffView::move_start),
    ("bottom", "Go to the last line", DiffView::move_end),
    ("page-down", "Move down a page", |v| v.page(KeyCode::PageDown)),
    ("page-up", "Move up a page", |v| v.page(KeyCode::PageUp)),
    ("next-hunk", "Next change", DiffView::next_hunk),
    ("prev-hunk", "Previous change", DiffView::prev_hunk),
    ("revert", "Revert the change at the cursor", DiffView::do_revert),
    ("exit", "Back to the file", DiffView::request_exit),
    ("command-line", "The diff command line (:)", DiffView::activate_cmdline),
];

const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("j", "down"),
    ("Down", "down"),
    ("k", "up"),
    ("Up", "up"),
    ("g", "top"),
    ("G", "bottom"),
    ("PageDown", "page-down"),
    ("Space", "page-down"),
    ("PageUp", "page-up"),
    ("n", "next-hunk"),
    ("N", "prev-hunk"),
    ("R", "revert"),
    ("Esc", "exit"),
    ("q", "exit"),
    ("Enter", "exit"),
    (":", "command-line"),
];

impl KeyBound for DiffView {
    fn binding_class() -> &'static str {
        "diff"
    }

    fn actions() -> Vec<ActionMeta> {
        action_metas(ACTIONS)
    }

    fn default_keys() -> &'static [(&'static str, &'static str)] {
        DEFAULT_KEYS
    }

    fn run_action(&mut self, action: &str) -> HandleResult {
        let result = run_view_action(ACTIONS, self, action);
        self.group.mark_dirty();
        result
    }
}

impl KeyDispatch for DiffView {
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
