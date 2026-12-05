//! The actions of class `replace` (M-x replace preview) and their keys.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use super::SearchReplaceView;
use crate::commands::CM_TAB_CLOSE;
use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

const ACTIONS: &[ViewAction<SearchReplaceView>] = &[
    ("down", "Next match", SearchReplaceView::move_down),
    ("up", "Previous match", SearchReplaceView::move_up),
    ("page-down", "Move down a page", |v| v.page(KeyCode::PageDown)),
    ("page-up", "Move up a page", |v| v.page(KeyCode::PageUp)),
    ("apply", "Replace this match", SearchReplaceView::apply_current),
    ("skip", "Skip to the next match", SearchReplaceView::advance_cursor),
    ("apply-all", "Replace every match", SearchReplaceView::apply_all),
    ("open", "Open the match in the editor", |v| v.open_current()),
    ("stop", "Stop the search", |v| v.task.cancel()),
    ("close", "Close the preview", |v| {
        v.state.put_command(CM_TAB_CLOSE, None)
    }),
];

const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("j", "down"),
    ("Down", "down"),
    ("k", "up"),
    ("Up", "up"),
    ("PageDown", "page-down"),
    ("PageUp", "page-up"),
    ("Enter", "apply"),
    ("n", "skip"),
    ("A", "apply-all"),
    ("Right", "open"),
    ("C-c", "stop"),
    ("q", "close"),
    ("Esc", "close"),
];

impl KeyBound for SearchReplaceView {
    fn binding_class() -> &'static str {
        "replace"
    }

    fn actions() -> Vec<ActionMeta> {
        action_metas(ACTIONS)
    }

    fn default_keys() -> &'static [(&'static str, &'static str)] {
        DEFAULT_KEYS
    }

    fn run_action(&mut self, action: &str) -> HandleResult {
        let result = run_view_action(ACTIONS, self, action);
        self.state.mark_dirty();
        result
    }
}

impl KeyDispatch for SearchReplaceView {
    fn class_keys(&mut self) -> &mut ClassKeys {
        &mut self.keys
    }

    fn run_bound_action(&mut self, name: &str, _arg: Option<u16>) -> HandleResult {
        self.run_action(name)
    }

    fn put(&mut self, id: CommandId, data: Option<Box<dyn Any + Send>>) {
        self.state.put_command(id, data);
    }
}
