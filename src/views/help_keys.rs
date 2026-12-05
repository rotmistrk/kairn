//! The actions of class `help` (help pages) and their default keys.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

use super::HelpView;

const ACTIONS: &[ViewAction<HelpView>] = &[
    ("down", "Next line", |v| {
        if v.cursor + 1 < v.lines.len() {
            v.move_to(v.cursor + 1);
        }
    }),
    ("up", "Previous line", |v| {
        if v.cursor > 0 {
            v.move_to(v.cursor - 1);
        }
    }),
    ("top", "Go to the first line", |v| v.move_to(0)),
    ("bottom", "Go to the last line", |v| {
        v.move_to(v.lines.len().saturating_sub(1))
    }),
    ("page-down", "Move down a page", |v| v.page(KeyCode::PageDown)),
    ("page-up", "Move up a page", |v| v.page(KeyCode::PageUp)),
    ("follow", "Open the topic of a → line", |v| {
        drop_result(v.handle_enter())
    }),
];

const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("j", "down"),
    ("Down", "down"),
    ("k", "up"),
    ("Up", "up"),
    ("g", "top"),
    ("Home", "top"),
    ("G", "bottom"),
    ("End", "bottom"),
    ("PageDown", "page-down"),
    ("PageUp", "page-up"),
    ("Enter", "follow"),
];

/// Enter on a line without a topic does nothing.
fn drop_result(_: HandleResult) {}

impl KeyBound for HelpView {
    fn binding_class() -> &'static str {
        "help"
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

impl KeyDispatch for HelpView {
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
