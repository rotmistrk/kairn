//! HelpView — topic-based help with cross-reference navigation.

use txv_core::cell::Style;
use txv_core::keymap::KeyBound;
use txv_core::palette::{palette, StyleId};
use txv_core::prelude::*;

use crate::help_topic_keys::help_entries;
use crate::help_topics::generate_topic;
use crate::keymap::{ClassKeys, KeyDispatch, SharedBindings};

use super::list_window::ListWindow;
use super::scroll_util::ensure_visible;

#[path = "help_keys.rs"]
mod help_keys;

pub struct HelpView {
    state: ViewState,
    lines: Vec<String>,
    cursor: usize,
    scroll: usize,
    topic: String,
    /// The live `help` key bindings (and the registry the pages list).
    keys: ClassKeys,
}

impl HelpView {
    /// `bindings`: the application's key bindings (pages list them live).
    pub fn new(topic: &str, bindings: SharedBindings) -> Self {
        let content = generate_topic(topic, &help_entries(&bindings));
        let lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
        Self {
            state: ViewState::default(),
            lines,
            cursor: 0,
            scroll: 0,
            topic: topic.to_string(),
            keys: ClassKeys::new(Self::binding_class(), bindings),
        }
    }

    fn navigate_to(&mut self, topic: &str) {
        let content = generate_topic(topic, &help_entries(self.keys.bindings()));
        self.lines = content.lines().map(|l| l.to_string()).collect();
        self.cursor = 0;
        self.scroll = 0;
        self.topic = topic.to_string();
        self.state.mark_dirty();
    }

    fn visible_rows(&self) -> usize {
        self.state.bounds().h() as usize
    }

    fn sync_scroll(&mut self) {
        self.scroll = ensure_visible(self.cursor, self.scroll, self.visible_rows());
    }

    fn handle_enter(&mut self) -> HandleResult {
        let topic = self
            .lines
            .get(self.cursor)
            .and_then(|line| extract_crossref(line))
            .map(|t| t.to_string());
        if let Some(t) = topic {
            self.navigate_to(&t);
            return HandleResult::Consumed;
        }
        HandleResult::Ignored
    }

    fn move_to(&mut self, line: usize) {
        self.cursor = line.min(self.lines.len().saturating_sub(1));
        self.sync_scroll();
        self.state.mark_dirty();
    }

    fn page(&mut self, code: KeyCode) {
        let window = ListWindow::at(self.cursor, self.scroll).rows(self.visible_rows(), self.lines.len());
        if let Some(w) = window.paged(code) {
            self.cursor = w.cursor();
            self.scroll = w.scroll();
            self.state.mark_dirty();
        }
    }
}

impl View for HelpView {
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
        "Help"
    }

    fn draw(&mut self) {
        let w = self.state.buffer_mut().width();
        let h = self.state.buffer_mut().height();
        if w == 0 || h == 0 {
            return;
        }
        let pal = palette();
        let normal = Style::default();
        let dim = pal.style(StyleId::Dim);
        let cursor_style = if self.state.is_focused() {
            pal.style(StyleId::CursorFocused)
        } else {
            pal.style(StyleId::CursorUnfocused)
        };
        for row in 0..h as usize {
            let idx = self.scroll + row;
            let y = row as u16;
            if idx >= self.lines.len() {
                self.state.buffer_mut().hline(0, y, w, ' ', normal);
                continue;
            }
            let line = &self.lines[idx];
            let style = if idx == self.cursor {
                cursor_style
            } else if is_crossref(line) {
                dim
            } else {
                normal
            };
            self.state.buffer_mut().print_line(0, y, line, w, style);
        }
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        if let Event::Key(key) = event {
            return self.dispatch_key(*key);
        }
        HandleResult::Ignored
    }
}

fn is_crossref(line: &str) -> bool {
    line.trim_start().starts_with("→ :help ")
}

fn extract_crossref(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let rest = trimmed.strip_prefix("→ :help ")?;
    Some(rest.split_whitespace().next().unwrap_or(rest.trim()))
}
