//! The actions of class `log` (git log) and their default keys: movement,
//! paging, more commits, repository filter, baselines.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use crate::commands::{BaseChange, CM_GIT_SET_BASE, CM_TAB_CLOSE};

use super::git_log::GitLogView;
use super::list_window::ListWindow;
use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

const ACTIONS: &[ViewAction<GitLogView>] = &[
    ("down", "Next (older) commit", |v| v.move_to(v.cursor + 1)),
    ("up", "Previous (newer) commit", |v| {
        v.move_to(v.cursor.saturating_sub(1))
    }),
    ("page-down", "Move down a page", |v| v.page(KeyCode::PageDown)),
    ("page-up", "Move up a page", |v| v.page(KeyCode::PageUp)),
    ("more", "Load the next page of older commits", GitLogView::load_more),
    (
        "cycle-repo",
        "All repositories, then each in turn",
        GitLogView::cycle_repo,
    ),
    ("close", "Close the log", |v| v.state.put_command(CM_TAB_CLOSE, None)),
    ("set-base", "Baseline this repository at the commit", |v| {
        v.request_base_change('b')
    }),
    ("clear-base", "Clear this repository's baseline", |v| {
        v.request_base_change('B')
    }),
    ("snapshot", "Baseline every repository at the commit's time", |v| {
        v.request_base_change('t')
    }),
    ("clear-all-bases", "Clear every baseline", |v| {
        v.request_base_change('T')
    }),
];

const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("j", "down"),
    ("Down", "down"),
    ("k", "up"),
    ("Up", "up"),
    ("PageDown", "page-down"),
    ("PageUp", "page-up"),
    ("m", "more"),
    ("r", "cycle-repo"),
    ("q", "close"),
    ("b", "set-base"),
    ("B", "clear-base"),
    ("t", "snapshot"),
    ("T", "clear-all-bases"),
];

impl KeyBound for GitLogView {
    fn binding_class() -> &'static str {
        "log"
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

impl KeyDispatch for GitLogView {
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

impl GitLogView {
    fn move_to(&mut self, idx: usize) {
        if idx < self.entries.len() {
            self.cursor = idx;
            self.sync_scroll();
            self.state.mark_dirty();
        }
    }

    fn page(&mut self, code: KeyCode) {
        let window = ListWindow::at(self.cursor, self.scroll).rows(self.visible_height(), self.entries.len());
        if let Some(w) = window.paged(code) {
            self.cursor = w.cursor();
            self.scroll = w.scroll();
            self.state.mark_dirty();
        }
    }

    /// m: the next page of older commits.
    fn load_more(&mut self) {
        if self.more {
            let request = self.request.more();
            self.reload(request);
        }
    }

    /// r: all repositories, then each one in turn, then all again.
    fn cycle_repo(&mut self) {
        let current = self
            .request
            .repo()
            .and_then(|r| self.repos.iter().position(|(p, _)| p == r));
        let next = match current {
            None => self.repos.first(),
            Some(i) => self.repos.get(i + 1),
        };
        let request = self.request.clone().with_repo(next.map(|(p, _)| p.clone()));
        self.cursor = 0;
        self.scroll = 0;
        self.reload(request);
    }

    /// b: baseline this repository at the selected commit; B: clear it;
    /// t: the whole workspace as of the selected commit's time; T: clear all.
    /// The handler applies the change and broadcasts the new baselines.
    fn request_base_change(&mut self, key: char) {
        let Some(entry) = self.entries.get(self.cursor) else {
            return;
        };
        let repo = entry.root.clone();
        let change = match key {
            'b' => BaseChange::Set {
                repo,
                commit: entry.hash.clone(),
            },
            'B' => BaseChange::Clear { repo },
            't' => BaseChange::Snapshot {
                repo,
                commit: entry.hash.clone(),
                time: entry.time_secs,
            },
            _ => BaseChange::ClearAll,
        };
        self.state.put_command(CM_GIT_SET_BASE, Some(Box::new(change)));
    }
}
