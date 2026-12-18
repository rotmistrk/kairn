//! Draw a layered graph top to bottom: a row of boxes, then the arrows down
//! to the next row, and so on.

use super::layered::Layered;
use super::layers::layer;
use super::model::Graph;
use super::order::order;
use super::place::{box_width, place};
use super::placed::Placed;
use super::render_gap::{draw_gap, Gap};
use super::slot::Slot;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;
use crate::diagram::route::LineGrid;

/// Rows of a node's box.
const BOX_ROWS: usize = 3;

/// The picture of `graph`, arrows pointing down.
pub fn render(graph: &Graph) -> Canvas {
    let mut canvas = Canvas::new();
    if graph.nodes().is_empty() {
        return canvas;
    }
    let mut layered = Layered::build(graph, &layer(graph));
    order(&mut layered);
    let placed = place(graph, &layered);
    let mut grid = LineGrid::new();
    let mut y = 0;
    for r in 0..layered.rows.len() {
        draw_row(&mut canvas, &mut grid, graph, (&layered, &placed), (r, y));
        y += BOX_ROWS;
        if r + 1 < layered.rows.len() {
            let gap = Gap::new(graph, &layered, &placed, r);
            y += draw_gap(&mut canvas, &mut grid, &gap, y);
        }
    }
    grid.paint(&mut canvas);
    canvas
}

/// Boxes of row `r` from screen row `y`; pass slots get a line straight through.
fn draw_row(canvas: &mut Canvas, grid: &mut LineGrid, graph: &Graph, at: (&Layered, &Placed), row: (usize, usize)) {
    let (layered, placed) = at;
    let (r, y) = row;
    for &slot in &layered.rows[r] {
        let cx = placed.center(slot);
        match layered.slots[slot] {
            Slot::Pass => grid.vertical(cx, y, y + BOX_ROWS - 1),
            Slot::Node(n) => {
                let label = graph.nodes()[n].label();
                let w = box_width(label);
                let x0 = cx - w / 2;
                canvas.frame((x0, y), (w, BOX_ROWS), ['┌', '┐', '└', '┘']);
                canvas.text(x0 + 2, y + 1, label, Role::Text);
                if layered.segments.iter().any(|s| s.upper == slot) {
                    canvas.put(cx, y + BOX_ROWS - 1, '┬', Role::Frame);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;
