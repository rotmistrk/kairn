//! Splitting one Markdown pipe-table line into cells (GFM rules).
//!
//! A cell boundary is an unescaped `|`. GFM requires the escape `\|`
//! even inside code spans, so backticks do not protect a pipe. The
//! outer pipes are optional. Cell text is trimmed; escapes are kept, so
//! writing a cell back reproduces the file text.

use std::ops::Range;

/// Char ranges of each cell's trimmed text in `line`.
pub fn cell_spans(line: &str) -> Vec<Range<usize>> {
    let chars: Vec<char> = line.chars().collect();
    cell_pieces(line)
        .into_iter()
        .map(|piece| trim_span(&chars, piece))
        .collect()
}

/// Char ranges of each cell's whole piece in `line`: everything between
/// two pipes, spaces included. A piece's end is the index of the pipe
/// that closes it (or the line's length for the last cell).
pub fn cell_pieces(line: &str) -> Vec<Range<usize>> {
    let chars: Vec<char> = line.chars().collect();
    let mut bounds = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 2,
            '|' => {
                bounds.push(i);
                i += 1;
            }
            _ => i += 1,
        }
    }
    let mut pieces: Vec<Range<usize>> = Vec::new();
    let mut start = 0;
    for b in bounds.iter().copied().chain([chars.len()]) {
        pieces.push(start..b);
        start = b + 1;
    }
    drop_outer_empty(&mut pieces, &chars);
    pieces
}

/// The cells of `line`, trimmed, escapes kept.
pub fn split_row(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    cell_spans(line)
        .into_iter()
        .map(|r| chars[r].iter().collect())
        .collect()
}

/// True when `line` has at least one unescaped `|`.
pub fn has_pipe(line: &str) -> bool {
    let mut escaped = false;
    for ch in line.chars() {
        match (escaped, ch) {
            (true, _) => escaped = false,
            (false, '\\') => escaped = true,
            (false, '|') => return true,
            _ => {}
        }
    }
    false
}

/// A leading `|` leaves an empty first piece, a trailing `|` an empty
/// last one; neither is a cell.
fn drop_outer_empty(pieces: &mut Vec<Range<usize>>, chars: &[char]) {
    let blank = |r: &Range<usize>| chars[r.clone()].iter().all(|c| c.is_whitespace());
    if pieces.len() > 1 && pieces.last().is_some_and(blank) {
        pieces.pop();
    }
    if pieces.len() > 1 && pieces.first().is_some_and(blank) {
        pieces.remove(0);
    }
}

fn trim_span(chars: &[char], r: Range<usize>) -> Range<usize> {
    let mut start = r.start;
    let mut end = r.end;
    while start < end && chars[start].is_whitespace() {
        start += 1;
    }
    while end > start && chars[end - 1].is_whitespace() {
        end -= 1;
    }
    start..end
}
