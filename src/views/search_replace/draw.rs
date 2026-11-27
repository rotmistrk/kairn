//! SearchReplaceView drawing: header with search progress, one row per match.

use txv_core::cell::Style;
use txv_core::palette::{palette, StyleId};

use super::SearchReplaceView;
use crate::task_format::status_text;

impl SearchReplaceView {
    pub(super) fn draw_view(&mut self) {
        let w = self.state.buffer_mut().width();
        let h = self.state.buffer_mut().height();
        if w == 0 || h == 0 {
            return;
        }
        self.draw_header(w);
        for row in 1..h {
            self.draw_row(row, w);
        }
    }

    fn draw_header(&mut self, w: u16) {
        let applied = self.matches.iter().filter(|m| m.2).count();
        let search = self.task_progress().map(|p| status_text(&p)).unwrap_or_default();
        let header = format!(
            " /{}/{}/ {applied}/{} applied   {search}   [Enter n A q]",
            self.pattern,
            self.replacement,
            self.matches.len(),
        );
        let dim = palette().style(StyleId::Dim);
        self.state.buffer_mut().print_line(0, 0, &header, w, dim);
    }

    fn draw_row(&mut self, row: u16, w: u16) {
        let pal = palette();
        let idx = self.scroll + (row as usize - 1);
        let Some(m) = self.matches.get(idx) else {
            self.state.buffer_mut().hline(0, row, w, ' ', Style::default());
            return;
        };
        let style = if m.2 {
            pal.style(StyleId::StateSuccess)
        } else if idx == self.cursor {
            pal.style(StyleId::CursorFocused)
        } else {
            Style::default()
        };
        let rel = m.0.path.strip_prefix(&self.root).unwrap_or(&m.0.path);
        let prefix = format!("{}:{}: ", rel.display(), m.0.line + 1);
        let text = if m.2 {
            format!("{prefix}✓ {}", m.1)
        } else {
            format!("{prefix}{} → {}", m.0.text, m.1)
        };
        self.state.buffer_mut().print_line(0, row, &text, w, style);
    }
}
