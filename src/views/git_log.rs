//! GitLogView — scrollable commit history in the tool panel.
//!
//! Shows a `LogRequest`'s commits: `m` loads the next page, `r` cycles the
//! repository filter (all, then each repository), b/B/t/T set baselines
//! (`git_log_keys.rs`). The last row is a status line.

use crate::keymap::{ClassKeys, KeyDispatch, SharedBindings};
use std::collections::HashMap;
use std::path::PathBuf;
use txv_core::keymap::KeyBound;

use txv_core::cell::Color;
use txv_core::palette::{palette, StyleId};
use txv_core::prelude::*;

use crate::commands::CM_GIT_BASE_CHANGED;
use crate::git_log::{log_async, CommitEntry, LogState, SharedLog};
use crate::git_log_request::LogRequest;
use crate::git_repo::repo_key;

use super::scroll_util::ensure_visible;

/// Scrollable git commit log view.
pub struct GitLogView {
    pub(super) state: ViewState,
    pub(super) shared: SharedLog,
    pub(super) request: LogRequest,
    /// Repositories `r` cycles through: (working tree, name).
    pub(super) repos: Vec<(PathBuf, String)>,
    pub(super) entries: Vec<CommitEntry>,
    /// Older commits exist beyond the loaded ones.
    pub(super) more: bool,
    pub(super) cursor: usize,
    pub(super) scroll: usize,
    pub(super) done: bool,
    /// Currently active diff base hashes per repository.
    pub(super) current_base: HashMap<PathBuf, String>,
    /// The live `log` key bindings.
    pub(super) keys: ClassKeys,
}

impl GitLogView {
    /// Start loading `request`; `repos` are the filter choices for `r`;
    /// `bindings`: the application's key bindings (class `log`).
    pub fn new(request: LogRequest, repos: Vec<(PathBuf, String)>, bindings: SharedBindings) -> Self {
        Self {
            state: ViewState::default(),
            shared: log_async(&request),
            request,
            repos,
            entries: Vec::new(),
            more: false,
            cursor: 0,
            scroll: 0,
            done: false,
            current_base: HashMap::new(),
            keys: ClassKeys::new(Self::binding_class(), bindings),
        }
    }

    /// Set the current diff base map (shown with indicators).
    pub fn set_current_base(&mut self, base: HashMap<PathBuf, String>) {
        self.current_base = base;
        self.state.mark_dirty();
    }

    /// Run `request` (more commits, another repository); the cursor stays.
    pub(super) fn reload(&mut self, request: LogRequest) {
        self.shared = log_async(&request);
        self.request = request;
        self.done = false;
        self.state.mark_dirty();
    }

    fn sync_from_shared(&mut self) {
        if self.done {
            return;
        }
        let Ok(guard) = self.shared.lock() else {
            return;
        };
        let (entries, more) = match &*guard {
            LogState::Loading => return,
            LogState::Ready { entries, more } => (entries.clone(), *more),
            LogState::Error(e) => (vec![error_entry(e)], false),
        };
        drop(guard);
        self.entries = entries;
        self.more = more;
        self.cursor = self.cursor.min(self.entries.len().saturating_sub(1));
        self.done = true;
        self.sync_scroll();
        self.state.mark_dirty();
    }

    pub(super) fn sync_scroll(&mut self) {
        self.scroll = ensure_visible(self.cursor, self.scroll, self.visible_height());
    }

    /// Rows for commits (the last row is the status line).
    pub(super) fn visible_height(&self) -> usize {
        self.state.bounds().h().saturating_sub(1) as usize
    }

    pub(super) fn is_base_row(&self, entry: &CommitEntry) -> bool {
        self.current_base
            .get(&repo_key(&entry.root))
            .is_some_and(|b| *b == entry.hash)
    }

    /// Name of the repository filter in effect.
    pub(super) fn filter_name(&self) -> &str {
        let Some(repo) = self.request.repo() else {
            return "all repositories";
        };
        self.repos
            .iter()
            .find(|(r, _)| repo_key(r) == repo_key(repo))
            .map_or("one repository", |(_, name)| name.as_str())
    }
}

fn error_entry(message: &str) -> CommitEntry {
    CommitEntry {
        hash: String::new(),
        summary: message.to_string(),
        author: String::new(),
        time_secs: 0,
        decorations: Vec::new(),
        root: PathBuf::new(),
        root_color: Color::Reset,
    }
}

impl View for GitLogView {
    delegate_view_state!(state, override { title, draw, handle, select, unselect });

    fn select(&mut self) {
        self.state.set_focused(true);
        self.state.mark_dirty();
        self.keys.focused();
    }

    fn unselect(&mut self) {
        self.state.set_focused(false);
        self.state.mark_dirty();
        self.keys.unfocused();
    }

    fn title(&self) -> &str {
        "Log"
    }

    fn draw(&mut self) {
        let w = self.state.buffer_mut().width();
        let h = self.state.buffer_mut().height();
        if w == 0 || h == 0 {
            return;
        }
        if !self.done && self.entries.is_empty() {
            let dim = palette().style(StyleId::Dim);
            self.state.buffer_mut().print(0, 0, "Loading...", dim);
            return;
        }
        self.draw_rows(w, h.saturating_sub(1));
        self.draw_status_line(w, h - 1);
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Tick => self.sync_from_shared(),
            Event::Command {
                id: CM_GIT_BASE_CHANGED,
                data,
                ..
            } => {
                if let Some(map) = data.as_ref().and_then(|d| d.downcast_ref::<HashMap<PathBuf, String>>()) {
                    self.current_base = map.clone();
                    self.state.mark_dirty();
                }
            }
            Event::Key(key) => return self.dispatch_key(*key),
            _ => {}
        }
        // Broadcasts are for every view: observe, never consume.
        HandleResult::Ignored
    }
}
