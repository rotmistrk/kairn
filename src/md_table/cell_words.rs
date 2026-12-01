//! Word motions inside a table: `w`, `b` and `e` stay in the words of a
//! cell, then go on to the neighbouring cell, then to the next or previous
//! row (never onto a pipe, padding or the delimiter row).

use std::ops::Range;

use super::cell_nav::{row_above, row_below};
use super::split::cell_spans;

/// Which word motion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordMotion {
    /// `w`: start of the next word.
    Start,
    /// `b`: start of this or the previous word.
    Back,
    /// `e`: last character of this or the next word.
    End,
}

/// Where the motion takes (`line`, `col`) in the table `lines`: the new
/// (line, column), or None at the end (start for `Back`) of the table.
pub fn word_move(lines: &[String], line: usize, col: usize, motion: WordMotion) -> Option<(usize, usize)> {
    match motion {
        WordMotion::Start => forward(lines, line, col, false),
        WordMotion::End => forward(lines, line, col, true),
        WordMotion::Back => backward(lines, line, col),
    }
}

fn forward(lines: &[String], line: usize, col: usize, to_end: bool) -> Option<(usize, usize)> {
    let pick = |w: &Range<usize>| {
        if to_end {
            w.end - 1
        } else {
            w.start
        }
    };
    let ahead = |w: &Range<usize>| pick(w) > col;
    let text = lines.get(line)?;
    let cells = cell_spans(text);
    let here = cells.iter().rposition(|c| c.start <= col).unwrap_or(0);
    let words = words_of(text, &cells[here]);
    if let Some(w) = words.iter().find(|w| ahead(w)) {
        return Some((line, pick(w)));
    }
    if let Some(cell) = cells.get(here + 1) {
        let next = words_of(text, cell);
        return Some((line, next.first().map_or(cell.start, pick)));
    }
    let below = row_below(line, lines.len())?;
    let first = cell_spans(&lines[below]).into_iter().next()?;
    let words = words_of(&lines[below], &first);
    Some((below, words.first().map_or(first.start, pick)))
}

fn backward(lines: &[String], line: usize, col: usize) -> Option<(usize, usize)> {
    let text = lines.get(line)?;
    let cells = cell_spans(text);
    let here = cells.iter().rposition(|c| c.start <= col).unwrap_or(0);
    let words = words_of(text, &cells[here]);
    if let Some(w) = words.iter().rev().find(|w| w.start < col) {
        return Some((line, w.start));
    }
    if here > 0 {
        let cell = &cells[here - 1];
        return Some((line, words_of(text, cell).last().map_or(cell.start, |w| w.start)));
    }
    let above = row_above(line)?;
    let cell = cell_spans(&lines[above]).pop()?;
    Some((
        above,
        words_of(&lines[above], &cell).last().map_or(cell.start, |w| w.start),
    ))
}

/// Character classes of vi words: letters and digits, other symbols, space.
fn class(ch: char) -> u8 {
    if ch.is_whitespace() {
        0
    } else if ch.is_alphanumeric() || ch == '_' {
        1
    } else {
        2
    }
}

/// The words (runs of one class, not space) of `cell`, as column ranges.
fn words_of(text: &str, cell: &Range<usize>) -> Vec<Range<usize>> {
    let chars: Vec<char> = text.chars().collect();
    let mut words: Vec<Range<usize>> = Vec::new();
    let mut i = cell.start;
    while i < cell.end.min(chars.len()) {
        let kind = class(chars[i]);
        let start = i;
        while i < cell.end.min(chars.len()) && class(chars[i]) == kind {
            i += 1;
        }
        if kind != 0 {
            words.push(start..i);
        }
    }
    words
}
