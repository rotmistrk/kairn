//! Search & Replace view — project-wide find-and-replace with confirmation.
//!
//! Owns its search (`task.rs`): matches stream in while it runs, Ctrl-C
//! stops it, closing the tab cancels it.

mod apply;
mod draw;
mod task;

use regex::Regex;
use txv_core::prelude::*;

use crate::commands::{OpenFileRequest, CM_OPEN_FILE, CM_TAB_CLOSE};
use crate::root_paths::RootPaths;
use crate::task_handle::TaskHandle;
use crate::views::list_window::ListWindow;
use crate::views::result_entry::ResultEntry;

/// (entry, replacement_line, applied)
type ReplaceMatch = (ResultEntry, String, bool);

/// Search & Replace view — displays matches, allows per-match or bulk apply.
pub struct SearchReplaceView {
    state: ViewState,
    matches: Vec<ReplaceMatch>,
    re: Regex,
    pattern: String,
    replacement: String,
    cursor: usize,
    scroll: usize,
    title: String,
    /// Workspace roots: how locations are shown (`rootName:path` with several).
    roots: RootPaths,
    task: TaskHandle,
    done: bool,
}

impl SearchReplaceView {
    /// `task` searches for `re`; `pattern` is how the user typed it.
    pub fn new(pattern: &str, re: Regex, replacement: &str, roots: RootPaths, task: TaskHandle) -> Self {
        Self {
            state: ViewState::default(),
            matches: Vec::new(),
            re,
            pattern: pattern.to_string(),
            replacement: replacement.to_string(),
            cursor: 0,
            scroll: 0,
            title: format!("replace:{pattern}"),
            roots,
            task,
            done: false,
        }
    }

    fn advance_cursor(&mut self) {
        if let Some(i) = (self.cursor + 1..self.matches.len()).find(|&i| !self.matches[i].2) {
            self.cursor = i;
            self.ensure_visible();
        }
    }

    fn ensure_visible(&mut self) {
        let h = self.list_height();
        if h == 0 {
            return;
        }
        if self.cursor < self.scroll {
            self.scroll = self.cursor;
        } else if self.cursor >= self.scroll + h {
            self.scroll = self.cursor - h + 1;
        }
    }

    /// Rows for matches (the first row is the header).
    fn list_height(&self) -> usize {
        self.state.bounds().h().saturating_sub(1) as usize
    }

    fn page(&mut self, code: KeyCode) {
        let window = ListWindow::at(self.cursor, self.scroll).rows(self.list_height(), self.matches.len());
        if let Some(w) = window.paged(code) {
            self.cursor = w.cursor();
            self.scroll = w.scroll();
        }
    }

    fn move_down(&mut self) {
        if self.cursor + 1 < self.matches.len() {
            self.cursor += 1;
            self.ensure_visible();
        }
    }

    fn move_up(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
        self.ensure_visible();
    }

    fn open_current(&self) {
        if let Some(m) = self.matches.get(self.cursor) {
            let req = OpenFileRequest::at(m.0.path.clone(), m.0.line, 0);
            self.state.put_command(CM_OPEN_FILE, Some(Box::new(req)));
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> HandleResult {
        match key.code() {
            KeyCode::Char('c') if key.modifiers().ctrl() => self.task.cancel(),
            KeyCode::Down | KeyCode::Char('j') => self.move_down(),
            KeyCode::Up | KeyCode::Char('k') => self.move_up(),
            KeyCode::PageDown | KeyCode::PageUp => self.page(key.code()),
            KeyCode::Enter => self.apply_current(),
            KeyCode::Char('n') => self.advance_cursor(),
            KeyCode::Char('A') => self.apply_all(),
            KeyCode::Char('q') | KeyCode::Esc => self.state.put_command(CM_TAB_CLOSE, None),
            KeyCode::Right => self.open_current(),
            _ => return HandleResult::Ignored,
        }
        self.state.mark_dirty();
        HandleResult::Consumed
    }
}

impl View for SearchReplaceView {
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
