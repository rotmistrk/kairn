//! CsvView cursor movement and viewport scrolling: arrows, jumps, PgUp/PgDn,
//! and keeping the cursor cell on screen.

use txv_core::prelude::*;

use super::CsvView;
use crate::views::list_window::ListWindow;

pub(super) fn handle_jump_top(view: &mut CsvView) {
    view.cursor_row = 0;
    ensure_visible(view);
}

pub(super) fn handle_jump_bottom(view: &mut CsvView) {
    view.cursor_row = view.visible_rows.len().saturating_sub(1);
    ensure_visible(view);
}

pub(super) fn handle_nav_down(view: &mut CsvView) {
    if view.cursor_row + 1 < view.visible_rows.len() {
        view.cursor_row += 1;
        ensure_visible(view);
    }
}

pub(super) fn handle_nav_up(view: &mut CsvView) {
    view.cursor_row = view.cursor_row.saturating_sub(1);
    ensure_visible(view);
}

pub(super) fn handle_nav_right(view: &mut CsvView) {
    if view.cursor_col + 1 < view.ncols() {
        view.cursor_col += 1;
        ensure_col_visible(view);
    }
}

pub(super) fn handle_nav_left(view: &mut CsvView) {
    view.cursor_col = view.cursor_col.saturating_sub(1);
    ensure_col_visible(view);
}

/// Rows available for data (the header row, if any, takes one).
fn data_height(view: &CsvView) -> usize {
    let h = view.group.bounds().h() as usize;
    h.saturating_sub(usize::from(view.headers.is_some()))
}

pub(super) fn handle_page(view: &mut CsvView, code: KeyCode) {
    let window = ListWindow::at(view.cursor_row, view.scroll_row).rows(data_height(view), view.visible_rows.len());
    if let Some(w) = window.paged(code) {
        view.cursor_row = w.cursor();
        view.scroll_row = w.scroll();
    }
}

pub(super) fn ensure_visible(view: &mut CsvView) {
    let data_h = data_height(view);
    if data_h == 0 {
        return;
    }
    if view.cursor_row < view.scroll_row {
        view.scroll_row = view.cursor_row;
    } else if view.cursor_row >= view.scroll_row + data_h {
        view.scroll_row = view.cursor_row - data_h + 1;
    }
}

pub(super) fn ensure_col_visible(view: &mut CsvView) {
    let vp_w = view.group.bounds().w();
    if vp_w == 0 {
        return;
    }
    // If cursor is left of scroll, snap scroll to cursor col
    if view.cursor_col < view.scroll_col {
        view.scroll_col = view.cursor_col;
        return;
    }
    // Compute pixel offset of cursor col's right edge from scroll_col
    let mut x: u16 = 0;
    for col in view.scroll_col..=view.cursor_col {
        let w = view.col_widths.get(col).copied().unwrap_or(0);
        x += w + 1; // +1 for separator
    }
    // If cursor col extends beyond viewport, advance scroll_col
    while x > vp_w && view.scroll_col < view.cursor_col {
        let w = view.col_widths.get(view.scroll_col).copied().unwrap_or(0);
        x -= w + 1;
        view.scroll_col += 1;
    }
}
