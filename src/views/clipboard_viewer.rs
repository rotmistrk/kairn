//! ClipboardViewer — tool panel showing clipboard ring entries.

use txv_core::palette::{palette, StyleId};
use txv_core::prelude::*;

use txv_core::clipboard_ring::ClipboardHandle;

use super::list_window::ListWindow;
use super::scroll_util::ensure_visible;

pub struct ClipboardViewer {
    state: ViewState,
    clipboard: ClipboardHandle,
    scroll: usize,
    cursor: usize,
}

impl ClipboardViewer {
    pub fn new(clipboard: ClipboardHandle) -> Self {
        Self {
            state: ViewState::default(),
            clipboard,
            scroll: 0,
            cursor: 0,
        }
    }
}

impl View for ClipboardViewer {
    delegate_view_state!(state, override { title, draw, handle });

    fn title(&self) -> &str {
        "Clipboard"
    }

    fn draw(&mut self) {
        let w = self.state.buffer_mut().width();
        let h = self.state.buffer_mut().height();
        if w == 0 || h == 0 {
            return;
        }
        let Ok(ring) = self.clipboard.lock() else {
            return;
        };
        let entries = ring.entries();
        let normal = Style::default();
        let cur = if self.state.is_focused() {
            palette().style(StyleId::CursorFocused)
        } else {
            palette().style(StyleId::CursorUnfocused)
        };
        for row in 0..h as usize {
            let idx = self.scroll + row;
            let y = row as u16;
            let style = if idx == self.cursor {
                cur
            } else {
                normal
            };
            self.state.buffer_mut().hline(0, y, w, ' ', style);
            if let Some(entry) = entries.get(idx) {
                let line = entry.text().lines().next().unwrap_or("");
                let disp = if entry.line_count() > 1 {
                    format!("[{}L] {}", entry.line_count(), line)
                } else {
                    line.to_string()
                };
                let trunc: String = disp.chars().take(w as usize).collect();
                self.state.buffer_mut().print(0, y, &trunc, style);
            }
        }
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        if matches!(event, Event::Tick) {
            self.state.mark_dirty();
            return HandleResult::Ignored;
        }
        let Event::Key(key) = event else {
            return HandleResult::Ignored;
        };
        let entry_count = self.clipboard.lock().map(|r| r.len()).unwrap_or(0);
        match key.code() {
            KeyCode::Up | KeyCode::Char('k') => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.sync_scroll();
                }
                HandleResult::Consumed
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.cursor + 1 < entry_count {
                    self.cursor += 1;
                    self.sync_scroll();
                }
                HandleResult::Consumed
            }
            KeyCode::PageDown | KeyCode::PageUp => {
                self.page(key.code(), entry_count);
                HandleResult::Consumed
            }
            KeyCode::Enter => {
                if let Ok(mut ring) = self.clipboard.lock() {
                    let _: Option<&str> = ring.select(self.cursor);
                }
                self.state.mark_dirty();
                HandleResult::Consumed
            }
            _ => HandleResult::Ignored,
        }
    }
}

impl ClipboardViewer {
    fn sync_scroll(&mut self) {
        let h = self.state.bounds().h() as usize;
        self.scroll = ensure_visible(self.cursor, self.scroll, h);
        self.state.mark_dirty();
    }

    fn page(&mut self, code: KeyCode, entry_count: usize) {
        let h = self.state.bounds().h() as usize;
        if let Some(w) = ListWindow::at(self.cursor, self.scroll)
            .rows(h, entry_count)
            .paged(code)
        {
            self.cursor = w.cursor();
            self.scroll = w.scroll();
            self.state.mark_dirty();
        }
    }
}
