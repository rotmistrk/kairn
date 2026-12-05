//! The actions of class `git` (the changes panel) and their default keys.
//! The `git.*` settings are shorthands for rebinding them.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use super::GitChangesView;
use crate::commands::{CM_GIT_COMMIT_PROMPT, CM_GIT_STAGE, CM_GIT_UNSTAGE, CM_GIT_UNTRACK};
use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

const ACTIONS: &[ViewAction<GitChangesView>] = &[
    ("up", "Move up a row", |v| v.inner.move_up()),
    ("down", "Move down a row", |v| v.inner.move_down()),
    ("open", "Expand a group, or open the file's diff", |v| v.open(false)),
    ("open-focus", "Expand a group, or open the diff and focus it", |v| {
        v.open(true)
    }),
    ("collapse", "Collapse a group, or go to its parent", |v| {
        v.inner.collapse_or_parent()
    }),
    ("top", "Go to the first row", |v| v.inner.jump_top()),
    ("bottom", "Go to the last row", |v| v.inner.jump_bottom()),
    ("page-down", "Move down a page", |v| v.inner.page_down()),
    ("page-up", "Move up a page", |v| v.inner.page_up()),
    ("stage", "Stage the file (git.stage)", |v| v.on_selected(CM_GIT_STAGE)),
    ("unstage", "Unstage the file (git.unstage)", |v| {
        v.on_selected(CM_GIT_UNSTAGE)
    }),
    ("untrack", "Stop tracking the file (git.untrack)", |v| {
        v.on_selected(CM_GIT_UNTRACK)
    }),
    ("commit", "Commit the staged changes (git.commit)", |v| {
        v.inner.state_mut().put_command(CM_GIT_COMMIT_PROMPT, None)
    }),
];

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
    ("s", "stage"),
    ("u", "unstage"),
    ("x", "untrack"),
    ("c", "commit"),
];

impl GitChangesView {
    fn open(&mut self, focus: bool) {
        self.last_key_was_right = focus;
        self.inner.expand_or_open();
    }

    /// Put `id` with the selected file's path (nothing on a group row).
    fn on_selected(&mut self, id: CommandId) {
        let path: Option<String> = self.selected_path();
        if let Some(path) = path {
            self.inner.state_mut().put_command(id, Some(Box::new(path)));
        }
    }
}

impl KeyBound for GitChangesView {
    fn binding_class() -> &'static str {
        "git"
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

impl KeyDispatch for GitChangesView {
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
