//! The actions of class `results` (grep, build, test results).

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};
use txv_widgets::tiled_workspace::commands::CM_TW_FOCUS_PANEL;

use super::ResultsView;
use crate::commands::CM_TAB_CLOSE;

const ACTIONS: &[ViewAction<ResultsView>] = &[
    ("down", "Next result", ResultsView::next),
    ("up", "Previous result", ResultsView::prev),
    ("page-down", "Move down a page", |v| v.page(KeyCode::PageDown)),
    ("page-up", "Move up a page", |v| v.page(KeyCode::PageUp)),
    ("open", "Open the result", |v| v.open_current()),
    ("open-focus", "Open the result and focus the editor", |v| {
        v.open_current();
        v.state.put_command(CM_TW_FOCUS_PANEL, Some(Box::new(1usize)));
    }),
    ("next-open", "Next result, opened", |v| {
        v.next();
        v.open_current();
    }),
    ("prev-open", "Previous result, opened", |v| {
        v.prev();
        v.open_current();
    }),
    ("stop", "Stop the search or build", ResultsView::stop_task),
    ("close", "Close the results", |v| {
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
    ("Enter", "open"),
    ("Right", "open-focus"),
    ("n", "next-open"),
    ("p", "prev-open"),
    ("C-c", "stop"),
    ("q", "close"),
    ("Esc", "close"),
];

impl KeyBound for ResultsView {
    fn binding_class() -> &'static str {
        "results"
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

impl KeyDispatch for ResultsView {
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
