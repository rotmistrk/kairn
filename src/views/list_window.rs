//! ListWindow — cursor and scroll position of a list view, with PgUp/PgDn.
//!
//! Kairn's list views (results, problems, clipboard, log, messages) keep
//! their own `cursor` and `scroll` fields. Paging goes through txv's
//! `ScrollView` so every scrollable pages the same way: the viewport moves a
//! page and the cursor keeps its screen row.

use txv_core::event::KeyCode;
use txv_widgets::ScrollView;

/// Cursor and first visible row of `total` rows shown `height` rows at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ListWindow {
    cursor: usize,
    scroll: usize,
    height: usize,
    total: usize,
}

impl ListWindow {
    /// Window with the cursor on row `cursor` and row `scroll` at the top.
    pub(crate) fn at(cursor: usize, scroll: usize) -> Self {
        Self {
            cursor,
            scroll,
            height: 0,
            total: 0,
        }
    }

    /// Set the visible height and the number of rows in the list.
    pub(crate) fn rows(self, height: usize, total: usize) -> Self {
        Self { height, total, ..self }
    }

    /// PgUp/PgDn applied to this window; `None` for any other key.
    pub(crate) fn paged(self, code: KeyCode) -> Option<Self> {
        let mut view = ScrollView::new();
        view.set_viewport(self.height);
        view.set_total(self.total);
        view.scroll_to(self.scroll);
        let cursor = match code {
            KeyCode::PageDown => view.page_down(self.cursor),
            KeyCode::PageUp => view.page_up(self.cursor),
            _ => return None,
        };
        Some(Self {
            cursor,
            scroll: view.offset(),
            ..self
        })
    }

    pub(crate) fn cursor(&self) -> usize {
        self.cursor
    }

    pub(crate) fn scroll(&self) -> usize {
        self.scroll
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_down_moves_cursor_and_scroll_together() {
        let w = ListWindow::at(3, 0).rows(20, 200).paged(KeyCode::PageDown);
        assert_eq!(w.map(|w| (w.cursor(), w.scroll())), Some((22, 19)));
    }

    #[test]
    fn page_up_at_top_stays_at_top() {
        let w = ListWindow::at(0, 0).rows(20, 200).paged(KeyCode::PageUp);
        assert_eq!(w.map(|w| (w.cursor(), w.scroll())), Some((0, 0)));
    }

    #[test]
    fn other_keys_are_not_paging() {
        assert_eq!(ListWindow::at(0, 0).rows(20, 200).paged(KeyCode::Down), None);
    }
}
