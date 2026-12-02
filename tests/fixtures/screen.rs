//! Reading what a test harness drew: rows of text, and framed tables.
#![allow(dead_code)]

use txv_core::text::display_char_width;

use crate::helpers::TestHarness;

/// The text of screen row `y` (continuation cells of wide characters left out).
pub fn row_text(h: &TestHarness, y: u16) -> String {
    let Some(buf) = h.backend.buffer() else {
        return String::new();
    };
    let mut text = String::new();
    let mut x = 0;
    while x < buf.width() {
        let cell = buf.cell(x, y);
        text.push(cell.ch());
        // A wide character covers the next cell as well.
        x += if cell.width() >= 2 {
            2
        } else {
            1
        };
    }
    text
}

/// Every screen row.
pub fn screen_rows(h: &TestHarness) -> Vec<String> {
    let height = h.backend.buffer().map_or(0, |b| b.height());
    (0..height).map(|y| row_text(h, y)).collect()
}

/// The rows of the first framed table on screen, from its top border to its
/// bottom border, cut to the table's own width.
pub fn framed_table(h: &TestHarness) -> Vec<String> {
    let rows = screen_rows(h);
    let Some((top, line)) = rows.iter().enumerate().find(|(_, r)| r.contains('┌')) else {
        return Vec::new();
    };
    let x0 = columns_before(line, line.find('┌').unwrap_or(0));
    let x1 = columns_before(line, line.find('┐').unwrap_or(line.len()));
    let mut table = Vec::new();
    for row in &rows[top..] {
        table.push(slice_columns(row, x0, x1 + 1));
        if row.contains('└') {
            break;
        }
    }
    table
}

/// Display columns of every `│` in `row`.
pub fn vertical_lines(row: &str) -> Vec<usize> {
    let mut col = 0;
    let mut out = Vec::new();
    for ch in row.chars() {
        if ch == '│' {
            out.push(col);
        }
        col += usize::from(display_char_width(ch));
    }
    out
}

/// Display columns taken by the first `bytes` bytes of `s`.
fn columns_before(s: &str, bytes: usize) -> usize {
    s[..bytes].chars().map(|c| usize::from(display_char_width(c))).sum()
}

/// The characters of `row` in display columns `from..to`.
fn slice_columns(row: &str, from: usize, to: usize) -> String {
    let mut col = 0;
    let mut out = String::new();
    for ch in row.chars() {
        let w = usize::from(display_char_width(ch));
        if col >= from && col + w <= to {
            out.push(ch);
        }
        col += w;
    }
    out
}

/// The cursor line (1-based) the status bar shows as `LINE,COL`.
pub fn cursor_line(h: &TestHarness) -> usize {
    let height = h.backend.buffer().map_or(0, |b| b.height());
    let status = row_text(h, height.saturating_sub(1));
    status
        .split_whitespace()
        .find_map(|word| {
            let (line, col) = word.split_once(',')?;
            col.chars().all(|c| c.is_ascii_digit()).then(|| line.parse().ok())?
        })
        .unwrap_or(0)
}

/// The cursor's file position (line, column; both 1-based) as the status
/// bar shows it. In a table this is the physical position in the file, not
/// a position on the screen.
pub fn cursor_pos(h: &TestHarness) -> (usize, usize) {
    let height = h.backend.buffer().map_or(0, |b| b.height());
    let status = row_text(h, height.saturating_sub(1));
    status
        .split_whitespace()
        .find_map(|word| {
            let (line, col) = word.split_once(',')?;
            Some((line.parse().ok()?, col.parse().ok()?))
        })
        .unwrap_or((0, 0))
}

/// The characters drawn on the selection background, one string per screen
/// row. The character under a software cursor has the cursor's style, so it
/// is not among them.
pub fn selected_text(h: &TestHarness) -> Vec<String> {
    use txv_core::palette::{palette, StyleId};
    let Some(buf) = h.backend.buffer() else {
        return Vec::new();
    };
    let bg = palette().style(StyleId::VisualSelection).bg();
    let mut rows = Vec::new();
    // Row 0 is the tab bar, which uses the same background for its title.
    for y in 1..buf.height() {
        let row: String = (0..buf.width())
            .map(|x| buf.cell(x, y))
            .filter(|c| c.style().bg() == bg && c.width() > 0)
            .map(|c| c.ch())
            .collect();
        if !row.trim().is_empty() {
            rows.push(row.trim().to_string());
        }
    }
    rows
}
