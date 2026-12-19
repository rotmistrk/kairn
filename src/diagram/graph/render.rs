//! Draw a layered graph top to bottom: a row of boxes, then the arrows down
//! to the next row, and so on.

use super::edge::LineStyle;
use super::gap_input::GapInput;
use super::layered::Layered;
use super::layers::layer;
use super::model::Graph;
use super::node_box::draw_node;
use super::order::order;
use super::place::place;
use super::placed::Placed;
use super::render_gap::{band_of, draw_gap, Gap};
use super::slot::Slot;
use crate::diagram::canvas::Canvas;
use crate::diagram::route::LineGrid;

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
    let bands: Vec<usize> = (0..layered.rows.len()).map(|r| band_of(&input, r)).collect();
    // Top row of every row of boxes.
    let mut tops = vec![0];
    for (gap, band) in gaps.iter().zip(&bands) {
        let last = tops[tops.len() - 1];
        tops.push(last + band + gap.height());
    }
    let mut grid = LineGrid::new();
    for (r, &y) in tops.iter().enumerate() {
        draw_row(&mut canvas, &mut grid, graph, (&layered, &placed), (r, y, bands[r]));
    }
    for ((gap, &y), band) in gaps.iter().zip(&tops).zip(&bands) {
        draw_gap(&mut canvas, &mut grid, gap, y + band);
    }
    grid.paint(&mut canvas);
    canvas
}

/// Boxes of row `r` from screen row `y`, `band` rows tall; pass slots get a line straight through.
fn draw_row(
    canvas: &mut Canvas,
    grid: &mut LineGrid,
    graph: &Graph,
    at: (&Layered, &Placed),
    row: (usize, usize, usize),
) {
    let (layered, placed) = at;
    let (r, y, band) = row;
    for &slot in &layered.rows[r] {
        let cx = placed.center(slot);
        match layered.slots[slot] {
            Slot::Pass => {
                grid.set_style(pass_style(graph, layered, slot));
                grid.vertical(cx, y, y + band - 1);
            }
            Slot::Node(n) => {
                let (w, h) = (placed.box_width(slot), placed.box_along(slot));
                draw_node(canvas, &graph.nodes()[n], (cx - w / 2, y), (w, h));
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
