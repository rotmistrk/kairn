//! Fitting a table's columns into the pane width.
//!
//! Every column starts at its natural width. While the table is wider
//! than the pane, the widest column that may still shrink loses one
//! column of width. A column never shrinks below `min_col` (or below its
//! natural width when that is smaller), and a rigid column (numbers)
//! never shrinks. If everything is at its floor and the table is still
//! too wide, the table scrolls sideways.

/// Columns the frame itself takes for `ncols` columns: a border before
/// each column and one at the end, plus a space on each side of every
/// column's text.
pub fn frame_overhead(ncols: usize) -> usize {
    3 * ncols + 1
}

/// Column text widths for a pane `avail` columns wide.
pub fn fit_widths(natural: &[usize], rigid: &[bool], avail: usize, min_col: usize) -> Vec<usize> {
    let budget = avail.saturating_sub(frame_overhead(natural.len()));
    let floors: Vec<usize> = natural
        .iter()
        .zip(rigid)
        .map(|(n, rigid)| {
            if *rigid {
                *n
            } else {
                (*n).min(min_col.max(1))
            }
        })
        .collect();
    let mut widths = natural.to_vec();
    while widths.iter().sum::<usize>() > budget {
        let Some(col) = widest_shrinkable(&widths, &floors) else {
            break;
        };
        widths[col] -= 1;
    }
    widths
}

/// The widest column above its floor (the first on a tie).
fn widest_shrinkable(widths: &[usize], floors: &[usize]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (i, w) in widths.iter().enumerate() {
        if *w > floors[i] && best.is_none_or(|b| *w > widths[b]) {
            best = Some(i);
        }
    }
    best
}

/// Total width of the frame and columns.
pub fn table_width(widths: &[usize]) -> usize {
    widths.iter().sum::<usize>() + frame_overhead(widths.len())
}

#[cfg(test)]
#[path = "fit_tests.rs"]
mod tests;
