//! A window of a diagram picture as the cells of an editor line layout.

use txv_edit::view::LayoutCell;

use super::md_diagram_styles::DiagramStyles;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Cell;

/// Rows `top..top + rows` of `canvas`, from column `left`, at most `avail` columns wide.
pub fn paint(
    canvas: &Canvas,
    window: (usize, usize),
    size: (usize, usize),
    styles: &DiagramStyles,
) -> Vec<Vec<LayoutCell>> {
    let (top, left) = window;
    let (rows, avail) = size;
    (top..top + rows)
        .map(|y| {
            let cells = canvas.row(y);
            let from = left.min(cells.len());
            let to = (left + avail).min(cells.len());
            row_cells(&cells[from..to], from > 0, styles)
        })
        .collect()
}

/// One row; `cut_left`: the first cell may be the right half of a wide character.
fn row_cells(cells: &[Cell], cut_left: bool, styles: &DiagramStyles) -> Vec<LayoutCell> {
    let mut out = Vec::with_capacity(cells.len());
    for (i, cell) in cells.iter().enumerate() {
        if cell.ch() == Cell::CONTINUATION {
            if i == 0 && cut_left {
                out.push(LayoutCell::new(' ', styles.of(cell.role())));
            }
            continue;
        }
        out.push(LayoutCell::new(cell.ch(), styles.of(cell.role())));
    }
    out
}

#[cfg(test)]
#[path = "md_diagram_paint_tests.rs"]
mod tests;
