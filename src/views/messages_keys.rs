//! The actions of class `messages` (the message ring window).
//! `scroll` counts rows up from the newest message.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

use super::MessagesView;

const ACTIONS: &[ViewAction<MessagesView>] = &[
    ("up", "Scroll to older messages", |v| {
        if v.scroll < v.total() {
            v.scroll += 1;
        }
    }),
    ("down", "Scroll to newer messages", |v| {
        v.scroll = v.scroll.saturating_sub(1)
    }),
    ("oldest", "Go to the oldest message", |v| {
        v.scroll = v.total().saturating_sub(1)
    }),
    ("newest", "Go to the newest message", |v| v.scroll = 0),
    ("page-up", "Scroll a page up", |v| v.page(KeyCode::PageUp)),
    ("page-down", "Scroll a page down", |v| v.page(KeyCode::PageDown)),
];

const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("k", "up"),
    ("Up", "up"),
    ("j", "down"),
    ("Down", "down"),
    ("g", "oldest"),
    ("Home", "oldest"),
    ("G", "newest"),
    ("End", "newest"),
    ("PageUp", "page-up"),
    ("PageDown", "page-down"),
];

impl KeyBound for MessagesView {
    fn binding_class() -> &'static str {
        "messages"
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

impl KeyDispatch for MessagesView {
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
