//! Draw a layered graph left to right: a column of boxes, then the arrows
//! across to the next column, and so on.

use super::gap_input::GapInput;
use super::layered::Layered;
use super::layers::layer;
use super::model::Graph;
use super::node_box::{box_size, draw_node};
use super::order::order;
use super::place_lr::place_lr;
use super::placed::Placed;
use super::render_gap::Gap;
use super::render_gap_lr::{draw_gap_lr, gap_width, Columns};
use super::slot::Slot;
use crate::diagram::canvas::Canvas;
use crate::diagram::route::LineGrid;

/// The picture of `graph`, arrows pointing right.
pub fn render_lr(graph: &Graph) -> Canvas {
    let mut canvas = Canvas::new();
    if graph.nodes().is_empty() {
        return canvas;
    }
    let mut layered = Layered::build(graph, &layer(graph));
    order(&mut layered);
    let placed = place_lr(graph, &layered);
    let input = GapInput {
        graph,
        layered: &layered,
        placed: &placed,
    };
    let gaps: Vec<Gap> = (0..layered.rows.len().saturating_sub(1))
        .map(|r| Gap::new(&input, r))
        .collect();
    let cols = Columns::new(graph, &layered, &gaps);
    let mut grid = LineGrid::new();
    for r in 0..layered.rows.len() {
        draw_column(&mut canvas, &mut grid, graph, (&layered, &placed), (r, &cols));
    }
    for (r, gap) in gaps.iter().enumerate() {
        draw_gap_lr(&mut canvas, &mut grid, gap, (r, &cols));
    }
    grid.paint(&mut canvas);
    canvas
}

/// Boxes of column `r`, left aligned; pass slots get a line straight across.
fn draw_column(
    canvas: &mut Canvas,
    grid: &mut LineGrid,
    graph: &Graph,
    at: (&Layered, &Placed),
    col: (usize, &Columns),
) {
    let (layered, placed) = at;
    let (r, cols) = col;
    let x0 = cols.left(r);
    for &slot in &layered.rows[r] {
        let cy = placed.center(slot);
        match layered.slots[slot] {
            Slot::Pass => grid.horizontal(cy, x0, cols.right(r)),
            Slot::Node(n) => {
                let (w, h) = (placed.box_along(slot), placed.box_width(slot));
                draw_node(canvas, &graph.nodes()[n], (x0, cy - placed.anchor(slot)), (w, h));
            }
        }
    }
}

/// The widest box of column `r` (1 for a column of pass slots only).
pub(super) fn column_width(graph: &Graph, layered: &Layered, r: usize) -> usize {
    layered.rows[r]
        .iter()
        .map(|&s| match layered.slots[s] {
            Slot::Node(n) => box_size(&graph.nodes()[n]).0,
            Slot::Pass => 1,
        })
        .max()
        .unwrap_or(1)
}

/// The gap widths, for [`Columns`].
pub(super) fn gap_widths(gaps: &[Gap]) -> Vec<usize> {
    gaps.iter().map(gap_width).collect()
}

#[cfg(test)]
#[path = "render_lr_tests.rs"]
mod tests;
