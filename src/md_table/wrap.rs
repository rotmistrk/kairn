//! Word-wrapping a cell's drawn text into rows of a fixed width.
//!
//! Greedy: a row takes as many words as fit. A line break character
//! (`cell_text::BREAK`) ends a row. A word longer than the column is cut
//! at the column edge; the row gets a continuation mark in its last
//! column, so a cut row holds one character fewer. Widths are display
//! widths (CJK and emoji take 2).

use txv_core::text::display_char_width;

use super::cell_text::BREAK;
use super::wrap_row::WrapRow;

/// Display width of `chars`.
pub fn text_width(chars: &[char]) -> usize {
    chars.iter().map(|c| usize::from(display_char_width(*c))).sum()
}

fn is_wide(ch: char) -> bool {
    display_char_width(ch) == 2
}

/// Width of the widest line of `chars` (lines end at breaks).
pub fn widest_line(chars: &[char]) -> usize {
    chars.split(|c| *c == BREAK).map(text_width).max().unwrap_or(0)
}

/// The rows of `chars` in a column `width` wide (at least 1 row).
pub fn wrap(chars: &[char], width: usize) -> Vec<WrapRow> {
    let width = width.max(1);
    let mut rows = Vec::new();
    let mut start = 0;
    loop {
        let row = next_row(chars, start, width);
        let next = row.next();
        rows.push(row);
        if next >= chars.len() && !ended_by_break(chars, &row) {
            break;
        }
        start = next;
    }
    rows
}

/// A break at the very end of the text leaves one more (empty) row.
fn ended_by_break(chars: &[char], row: &WrapRow) -> bool {
    row.end() < chars.len() && chars[row.end()] == BREAK && row.next() >= chars.len() && row.next() > row.start()
}

fn next_row(chars: &[char], start: usize, width: usize) -> WrapRow {
    let mut used = 0;
    let mut last_space: Option<usize> = None;
    for (i, ch) in chars.iter().enumerate().skip(start) {
        let w = usize::from(display_char_width(*ch));
        if *ch == BREAK {
            return WrapRow::new(start, i, i + 1, false);
        }
        if used + w > width {
            return overflow_row(chars, start, i, width, last_space);
        }
        if *ch == ' ' {
            last_space = Some(i);
        }
        used += w;
    }
    WrapRow::new(start, chars.len(), chars.len(), false)
}

/// Character `at` does not fit: break at the last space, else cut the word.
fn overflow_row(chars: &[char], start: usize, at: usize, width: usize, last_space: Option<usize>) -> WrapRow {
    if chars[at] == ' ' {
        return WrapRow::new(start, at, at + 1, false);
    }
    if let Some(space) = last_space.filter(|s| *s > start) {
        return WrapRow::new(start, space, space + 1, false);
    }
    if at > start && is_wide(chars[at - 1]) && is_wide(chars[at]) {
        // Between two wide characters (CJK) is a normal place to break.
        return WrapRow::new(start, at, at, false);
    }
    let room = width.saturating_sub(1).max(1);
    let mut used = 0;
    let mut end = start;
    while end < chars.len() {
        let w = usize::from(display_char_width(chars[end]));
        if used + w > room && end > start {
            break;
        }
        used += w;
        end += 1;
    }
    WrapRow::new(start, end, end, true)
}

/// (row, x within the row) of drawn character `idx`. `idx` at the end of
/// the text is the position after the last character.
pub fn position(chars: &[char], rows: &[WrapRow], idx: usize) -> (usize, usize) {
    let row = rows
        .iter()
        .position(|r| r.holds(idx))
        .unwrap_or_else(|| rows.len().saturating_sub(1));
    let r = rows[row];
    let upto = idx.min(r.end()).max(r.start());
    (row, text_width(&chars[r.start()..upto]))
}

/// The drawn character in `row` at display column `x` (clamped to the end
/// of the row); the inverse of [`position`].
pub fn index_at(chars: &[char], rows: &[WrapRow], row: usize, x: usize) -> usize {
    let r = rows[row.min(rows.len() - 1)];
    let mut used = 0;
    for (idx, ch) in chars.iter().enumerate().take(r.end()).skip(r.start()) {
        let w = usize::from(display_char_width(*ch));
        if used + w > x {
            return idx;
        }
        used += w;
    }
    r.end()
}

#[cfg(test)]
#[path = "wrap_tests.rs"]
mod tests;
