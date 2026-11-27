//! ResultsView — quickfix-style list for LSP refs, grep, build errors.
//!
//! Opens in the tool panel. Enter opens file (keeps focus), Right opens + moves focus.
//! A grep results view owns its search (`task.rs`): Ctrl-C stops it, and
//! closing the tab cancels it and frees everything it found.

mod draw;
mod task;

use std::path::Path;

use txv_core::prelude::*;
use txv_widgets::tiled_workspace::commands::CM_TW_FOCUS_PANEL;

use crate::commands::{OpenFileRequest, CM_OPEN_FILE, CM_TAB_CLOSE};
use crate::open_files::file_key;
use crate::root_paths::RootPaths;
use crate::task_handle::TaskHandle;
use crate::task_progress::TaskKind;

use super::list_window::ListWindow;
pub use super::result_entry::ResultEntry;
use super::scroll_util::ensure_visible;

/// Quickfix-style results list view.
pub struct ResultsView {
    state: ViewState,
    entries: Vec<ResultEntry>,
    cursor: usize,
    scroll: usize,
    title: String,
    /// Workspace roots: how locations are shown (`rootName:path` with several).
    roots: RootPaths,
    done: bool,
    /// The task feeding this view, if it owns one (grep, build).
    task: Option<TaskHandle>,
    kind: TaskKind,
}

impl ResultsView {
    pub fn new(title: &str, entries: Vec<ResultEntry>) -> Self {
        Self::build(title, RootPaths::default(), entries, None)
    }

    /// Create an empty view that owns `task` and shows its results as they arrive.
    pub fn for_task(title: &str, roots: RootPaths, task: TaskHandle, kind: TaskKind) -> Self {
        let mut view = Self::build(title, roots, Vec::new(), Some(task));
        view.done = false;
        view.kind = kind;
        view
    }

    fn build(title: &str, roots: RootPaths, entries: Vec<ResultEntry>, task: Option<TaskHandle>) -> Self {
        Self {
            state: ViewState::default(),
            entries,
            cursor: 0,
            scroll: 0,
            title: title.to_string(),
            roots,
            done: true,
            task,
            kind: TaskKind::Search,
        }
    }

    pub fn with_roots(mut self, roots: RootPaths) -> Self {
        self.roots = roots;
        normalize_outside_roots(&mut self.entries, &self.roots);
        self
    }

    /// Append entries from a background task. Mark done when it completes.
    pub fn append(&mut self, mut entries: Vec<ResultEntry>, done: bool) {
        normalize_outside_roots(&mut entries, &self.roots);
        self.entries.extend(entries);
        self.done = done;
        self.state.mark_dirty();
    }

    pub fn current_entry(&self) -> Option<&ResultEntry> {
        self.entries.get(self.cursor)
    }

    pub fn entries(&self) -> &[ResultEntry] {
        &self.entries
    }

    pub fn next(&mut self) {
        if !self.entries.is_empty() {
            self.cursor = (self.cursor + 1) % self.entries.len();
            self.sync_scroll();
            self.state.mark_dirty();
        }
    }

    pub fn prev(&mut self) {
        if !self.entries.is_empty() {
            self.cursor = (self.cursor + self.entries.len() - 1) % self.entries.len();
            self.sync_scroll();
            self.state.mark_dirty();
        }
    }

    fn sync_scroll(&mut self) {
        let h = self.content_height();
        self.scroll = ensure_visible(self.cursor, self.scroll, h);
    }

    /// Rows available for entries (the last row is the status line).
    fn content_height(&self) -> usize {
        self.state.bounds().h().saturating_sub(1) as usize
    }

    fn page(&mut self, code: KeyCode) {
        let window = ListWindow::at(self.cursor, self.scroll).rows(self.content_height(), self.entries.len());
        if let Some(w) = window.paged(code) {
            self.cursor = w.cursor();
            self.scroll = w.scroll();
            self.state.mark_dirty();
        }
    }

    fn open_current(&self) {
        if let Some(entry) = self.entries.get(self.cursor) {
            let req = OpenFileRequest::at(entry.path.clone(), entry.line, entry.col);
            self.state.put_command(CM_OPEN_FILE, Some(Box::new(req)));
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        match key.code() {
            KeyCode::Char('c') if key.modifiers().ctrl() => self.stop_task(),
            KeyCode::Down | KeyCode::Char('j') => self.next(),
            KeyCode::Up | KeyCode::Char('k') => self.prev(),
            KeyCode::PageDown | KeyCode::PageUp => self.page(key.code()),
            KeyCode::Enter => self.open_current(),
            KeyCode::Right => {
                self.open_current();
                self.state.put_command(CM_TW_FOCUS_PANEL, Some(Box::new(1usize)));
            }
            KeyCode::Char('n') => {
                self.next();
                self.open_current();
            }
            KeyCode::Char('p') => {
                self.prev();
                self.open_current();
            }
            KeyCode::Char('q') | KeyCode::Esc => self.state.put_command(CM_TAB_CLOSE, None),
            _ => return HandleResult::Ignored,
        }
        HandleResult::Consumed
    }
}

/// Rewrite entry paths that are under no root to their canonical form, so
/// the root-relative display works however the path was spelled (symlinks,
/// /var vs /private/var). Entries already under a root are left untouched.
fn normalize_outside_roots(entries: &mut [ResultEntry], roots: &RootPaths) {
    if roots.paths().next().is_none() {
        return;
    }
    let outside = |p: &Path| !roots.paths().any(|r| p.starts_with(r));
    for entry in entries.iter_mut().filter(|e| outside(&e.path)) {
        entry.path = file_key(&entry.path);
    }
}

impl View for ResultsView {
    delegate_view_state!(state, override { title, draw, handle });

    fn title(&self) -> &str {
        &self.title
    }

    fn draw(&mut self) {
        self.draw_view();
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Tick => {
                self.poll_task();
                HandleResult::Ignored
            }
            Event::Key(key) => self.handle_key(key),
            _ => {
                if self.roots.update_from(event) {
                    self.state.mark_dirty();
                }
                HandleResult::Ignored
            }
        }
    }
}
