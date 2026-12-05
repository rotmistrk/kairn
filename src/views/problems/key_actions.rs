//! The actions of class `problems` (diagnostics list).

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

use super::ProblemsView;
use crate::commands::CM_TAB_CLOSE;

const ACTIONS: &[ViewAction<ProblemsView>] = &[
    ("down", "Next problem", ProblemsView::move_down),
    ("up", "Previous problem", ProblemsView::move_up),
    ("open", "Open the problem's location", ProblemsView::open_at_cursor),
    (
        "open-focus",
        "Open it and focus the editor",
        ProblemsView::open_and_focus,
    ),
    ("next-open", "Next problem, opened", |v| {
        v.move_down();
        v.open_at_cursor();
    }),
    ("prev-open", "Previous problem, opened", |v| {
        v.move_up();
        v.open_at_cursor();
    }),
    ("top", "Go to the first problem", |v| {
        v.cursor = 0;
        v.state.mark_dirty();
    }),
    ("bottom", "Go to the last problem", |v| {
        v.cursor = v.entries.len().saturating_sub(1);
        v.state.mark_dirty();
    }),
    ("page-down", "Move down a page", |v| v.page(KeyCode::PageDown)),
    ("page-up", "Move up a page", |v| v.page(KeyCode::PageUp)),
    ("close", "Close the problems", |v| {
        v.state.put_command(CM_TAB_CLOSE, None)
    }),
];

const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("j", "down"),
    ("Down", "down"),
    ("k", "up"),
    ("Up", "up"),
    ("Enter", "open"),
    ("Right", "open-focus"),
    ("n", "next-open"),
    ("p", "prev-open"),
    ("g", "top"),
    ("Home", "top"),
    ("G", "bottom"),
    ("End", "bottom"),
    ("PageDown", "page-down"),
    ("PageUp", "page-up"),
    ("q", "close"),
];

impl KeyBound for ProblemsView {
    fn binding_class() -> &'static str {
        "problems"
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

impl KeyDispatch for ProblemsView {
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
