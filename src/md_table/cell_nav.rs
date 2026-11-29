//! Moving between the cells of a table: which cell comes next, and where
//! in the line a cell's text starts and ends.
//!
//! Table line 0 is the header and line 1 the delimiter row, which has no
//! text to edit, so moves skip it.

use super::split::cell_spans;

/// The cell after `cell` on table line `line`: the next one in the row,
/// else the first of the next row. None after the last cell of the table
/// (`nlines` lines).
pub fn next_cell(line: usize, cell: usize, ncols: usize, nlines: usize) -> Option<(usize, usize)> {
    if line > 1 && cell + 1 < ncols {
        return Some((line, cell + 1));
    }
    if line == 0 && cell + 1 < ncols {
        return Some((0, cell + 1));
    }
    row_below(line, nlines).map(|next| (next, 0))
}

/// The cell before `cell`: the previous one in the row, else the last of
/// the previous row. None before the first cell.
pub fn prev_cell(line: usize, cell: usize, ncols: usize) -> Option<(usize, usize)> {
    if cell > 0 && line != 1 {
        return Some((line, cell - 1));
    }
    row_above(line).map(|prev| (prev, ncols.saturating_sub(1)))
}

/// The row under `line`, skipping the delimiter row.
pub fn row_below(line: usize, nlines: usize) -> Option<usize> {
    let next = if line == 0 {
        2
    } else {
        line + 1
    };
    (next < nlines).then_some(next)
}

/// The row above `line`, skipping the delimiter row.
pub fn row_above(line: usize) -> Option<usize> {
    match line {
        0 => None,
        2 => Some(0),
        n => Some(n - 1),
    }
}

/// File column of the first character of cell `cell`'s text (the last
/// cell if the row has fewer).
pub fn cell_start(text: &str, cell: usize) -> usize {
    let spans = cell_spans(text);
    spans.get(cell).or(spans.last()).map_or(0, |s| s.start)
}

/// File column just after cell `cell`'s text.
pub fn cell_end(text: &str, cell: usize) -> usize {
    let spans = cell_spans(text);
    spans.get(cell).or(spans.last()).map_or(0, |s| s.end)
}

/// One step left from `col`: inside the cell, else to the end of the
/// cell before. `insert` allows the position after the last character.
pub fn step_left(text: &str, col: usize, insert: bool) -> Option<usize> {
    let spans = cell_spans(text);
    let k = spans.iter().rposition(|s| s.start <= col).unwrap_or(0);
    let span = spans.get(k)?;
    if col > span.start {
        return Some((col - 1).min(last_col(span, insert)));
    }
    let prev = spans.get(k.checked_sub(1)?)?;
    Some(last_col(prev, insert))
}

/// One step right from `col`: inside the cell, else to the start of the
/// cell after.
pub fn step_right(text: &str, col: usize, insert: bool) -> Option<usize> {
    let spans = cell_spans(text);
    let k = spans.iter().rposition(|s| s.start <= col).unwrap_or(0);
    let span = spans.get(k)?;
    if col < span.start {
        return Some(span.start);
    }
    if col < last_col(span, insert) {
        return Some(col + 1);
    }
    spans.get(k + 1).map(|next| next.start)
}

/// The furthest the cursor goes in `span`.
fn last_col(span: &std::ops::Range<usize>, insert: bool) -> usize {
    if insert {
        span.end
    } else {
        span.end.saturating_sub(1).max(span.start)
    }
}
