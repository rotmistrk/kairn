//! The actions of class `clipboard` (the clipboard ring panel).

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use super::ClipboardViewer;
use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

const ACTIONS: &[ViewAction<ClipboardViewer>] = &[
    ("up", "Previous entry", |v| {
        if v.cursor > 0 {
            v.cursor -= 1;
            v.sync_scroll();
        }
    }),
    ("down", "Next entry", |v| {
        if v.cursor + 1 < v.entry_count() {
            v.cursor += 1;
            v.sync_scroll();
        }
    }),
    ("page-down", "Move down a page", |v| v.page(KeyCode::PageDown)),
    ("page-up", "Move up a page", |v| v.page(KeyCode::PageUp)),
    (
        "select",
        "Make the entry the one pasted next",
        ClipboardViewer::select_entry,
    ),
];

const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("k", "up"),
    ("Up", "up"),
    ("j", "down"),
    ("Down", "down"),
    ("PageDown", "page-down"),
    ("PageUp", "page-up"),
    ("Enter", "select"),
];

impl ClipboardViewer {
    fn select_entry(&mut self) {
        if let Ok(mut ring) = self.clipboard.lock() {
            let _: Option<&str> = ring.select(self.cursor);
        }
        self.state.mark_dirty();
    }
}

impl KeyBound for ClipboardViewer {
    fn binding_class() -> &'static str {
        "clipboard"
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

impl KeyDispatch for ClipboardViewer {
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
