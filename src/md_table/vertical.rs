//! Moving the cursor up and down a rendered table by screen row: inside a
//! wrapped cell first, then on to the row above or below (skipping the
//! delimiter row), keeping the same screen column.

use super::cell_box::CellBox;
use super::cell_nav::{row_above, row_below};
use super::table_layout::TableLayout;

/// Where one screen row down (or up) from file column `col` of table line
/// `idx` is: (table line, file column). None at the top or bottom of the
/// table.
pub fn vertical_move(layout: &TableLayout, idx: usize, col: usize, down: bool) -> Option<(usize, usize)> {
    let (row, x) = layout.locate(idx, col);
    let lines = layout.lines();
    let line = lines.get(idx)?;
    // Only the rows this cell has text on: a short cell ends early.
    let rows = line.cells().get(line.cell_at(col)).map_or(1, CellBox::height);
    if down {
        if row + 1 < rows {
            return Some((idx, layout.col_at(idx, row + 1, x)));
        }
        let next = row_below(idx, lines.len())?;
        return Some((next, layout.col_at(next, 0, x)));
    }
    if row > 0 {
        return Some((idx, layout.col_at(idx, row - 1, x)));
    }
    let prev = row_above(idx)?;
    let last = lines.get(prev)?.height() - 1;
    Some((prev, layout.col_at(prev, last, x)))
}
