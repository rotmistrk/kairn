//! Draw a layered graph top to bottom: a row of boxes, then the arrows down
//! to the next row, and so on.

use super::edge::LineStyle;
use super::gap_input::GapInput;
use super::layered::Layered;
use super::layers::layer;
use super::model::Graph;
use super::order::order;
use super::place::place;
use super::placed::Placed;
use super::render_gap::{draw_gap, Gap};
use super::slot::Slot;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;
use crate::diagram::route::LineGrid;
use crate::diagram::width::text_width;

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
    let input = GapInput {
        graph,
        layered: &layered,
        placed: &placed,
    };
    let gaps: Vec<Gap> = (0..layered.rows.len().saturating_sub(1))
        .map(|r| Gap::new(&input, r))
        .collect();
    // Top row of every row of boxes.
    let mut tops = vec![0];
    for gap in &gaps {
        let last = tops[tops.len() - 1];
        tops.push(last + BOX_ROWS + gap.height());
    }
    let mut grid = LineGrid::new();
    for (r, &y) in tops.iter().enumerate() {
        draw_row(&mut canvas, &mut grid, graph, (&layered, &placed), (r, y));
    }
    for (gap, &y) in gaps.iter().zip(&tops) {
        draw_gap(&mut canvas, &mut grid, gap, y + BOX_ROWS);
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
            Slot::Pass => {
                grid.set_style(pass_style(graph, layered, slot));
                grid.vertical(cx, y, y + BOX_ROWS - 1);
            }
            Slot::Node(n) => {
                let node = &graph.nodes()[n];
                let w = placed.box_width(slot);
                let x0 = cx - w / 2;
                canvas.frame((x0, y), (w, BOX_ROWS), node.shape().corners());
                let text_x = x0 + (w - text_width(node.label())) / 2;
                canvas.text(text_x, y + 1, node.label(), Role::Text);
            }
        }
    }
}

/// The style of the arrow passing through slot `slot`.
fn pass_style(graph: &Graph, layered: &Layered, slot: usize) -> LineStyle {
    layered
        .segments
        .iter()
        .find(|s| s.lower == slot)
        .map_or(LineStyle::Solid, |s| graph.edges()[s.edge].style())
}

#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;
