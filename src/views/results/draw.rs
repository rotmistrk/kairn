//! ResultsView drawing: entry rows and the status line.

use txv_core::cell::Style;
use txv_core::palette::{palette, StyleId};

use super::ResultsView;
use crate::task_format::status_text;
use crate::task_progress::TaskState;

impl ResultsView {
    pub(super) fn draw_view(&mut self) {
        let w = self.state.buffer_mut().width();
        let h = self.state.buffer_mut().height();
        if w == 0 || h == 0 {
            return;
        }
        let pal = palette();
        let dim = pal.style(StyleId::Dim);
        let normal = Style::default();
        let cursor_style = if self.state.is_focused() {
            pal.style(StyleId::CursorFocused)
        } else {
            pal.style(StyleId::CursorUnfocused)
        };
        self.draw_entries(w, h, dim, normal, cursor_style);
        self.draw_status_line(w, h);
    }

    fn draw_entries(&mut self, w: u16, h: u16, dim: Style, normal: Style, cursor_style: Style) {
        let content_h = h.saturating_sub(1) as usize;
        for row in 0..content_h {
            let idx = self.scroll + row;
            let y = row as u16;
            if idx >= self.entries.len() {
                self.state.buffer_mut().hline(0, y, w, ' ', normal);
                continue;
            }
            let entry = &self.entries[idx];
            let style = if idx == self.cursor {
                cursor_style
            } else {
                normal
            };
            self.state.buffer_mut().hline(0, y, w, ' ', style);
            let path_str = entry
                .path
                .strip_prefix(&self.root)
                .unwrap_or(&entry.path)
                .to_string_lossy();
            let loc = format!("{}:{}:", path_str, entry.line + 1);
            self.state.buffer_mut().print(
                0,
                y,
                &loc,
                if idx == self.cursor {
                    style
                } else {
                    dim
                },
            );
            let text_x = loc.len().min(w as usize) as u16;
            if text_x < w {
                self.state.buffer_mut().print(text_x, y, &entry.text, style);
            }
        }
    }

    fn draw_status_line(&mut self, w: u16, h: u16) {
        let (status, style_id) = self.status();
        let status_style = palette().style(style_id);
        let status_y = h - 1;
        self.state.buffer_mut().hline(0, status_y, w, ' ', status_style);
        self.state.buffer_mut().print(0, status_y, &status, status_style);
    }

    /// Status text and its style: from the owned search, else from `done` (builds, LSP lists).
    fn status(&self) -> (String, StyleId) {
        if let Some(p) = self.task_progress() {
            let style = match p.state() {
                TaskState::Running | TaskState::Stopped => StyleId::StateWarning,
                TaskState::Done if p.matches() == 0 => StyleId::StateError,
                TaskState::Done => StyleId::StateSuccess,
            };
            return (status_text(&p), style);
        }
        if !self.done {
            (
                format!("⟳ Searching... ({} found)", self.entries.len()),
                StyleId::StateWarning,
            )
        } else if self.entries.is_empty() {
            ("✗ No matches".to_string(), StyleId::StateError)
        } else {
            (format!("✓ {} results", self.entries.len()), StyleId::StateSuccess)
        }
    }
}
