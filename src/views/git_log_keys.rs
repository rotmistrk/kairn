//! GitLogView keys: movement, paging, more commits, repository filter, baselines.

use txv_core::prelude::*;

use crate::commands::{BaseChange, CM_GIT_SET_BASE, CM_TAB_CLOSE};

use super::git_log::GitLogView;
use super::list_window::ListWindow;

impl GitLogView {
    pub(super) fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        match key.code() {
            KeyCode::Char('j') | KeyCode::Down => self.move_to(self.cursor + 1),
            KeyCode::Char('k') | KeyCode::Up => self.move_to(self.cursor.saturating_sub(1)),
            KeyCode::PageDown | KeyCode::PageUp => self.page(key.code()),
            KeyCode::Char('m') => self.load_more(),
            KeyCode::Char('r') => self.cycle_repo(),
            KeyCode::Char('q') => self.state.put_command(CM_TAB_CLOSE, None),
            KeyCode::Char(c @ ('b' | 'B' | 't' | 'T')) => self.request_base_change(c),
            _ => return HandleResult::Ignored,
        }
        HandleResult::Consumed
    }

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
