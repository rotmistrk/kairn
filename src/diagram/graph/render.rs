//! Draw a layered graph top to bottom: a row of boxes, then the arrows down
//! to the next row, and so on.

use super::bands::{arrange, row_span};
use super::edge::LineStyle;
use super::frames::draw_frame;
use super::gap_input::GapInput;
use super::layered::Layered;
use super::model::Graph;
use super::node_box::draw_node;
use super::place::place;
use super::place::FRAME;
use super::placed::Placed;
use super::render_gap::{draw_gap, row_height, Gap};
use super::slot::Slot;
use crate::diagram::canvas::Canvas;
use crate::diagram::route::LineGrid;

/// The picture of `graph`, arrows pointing down.
pub fn render(graph: &Graph) -> Canvas {
    let mut canvas = Canvas::new();
    if graph.nodes().is_empty() {
        return canvas;
    }
    let (layered, bands) = arrange(graph);
    let placed = place(graph, &layered, &bands);
    let input = GapInput {
        graph,
        layered: &layered,
        placed: &placed,
    };
    let gaps: Vec<Gap> = (0..layered.rows.len().saturating_sub(1))
        .map(|r| Gap::new(&input, r))
        .collect();
    let heights: Vec<usize> = (0..layered.rows.len()).map(|r| row_height(&input, r)).collect();
    let starts = frame_starts(graph, &layered, &bands);
    let tops = row_tops(&gaps, &heights, &starts);
    let mut grid = LineGrid::new();
    for (r, &y) in tops.iter().enumerate() {
        draw_row(&mut canvas, &mut grid, graph, (&layered, &placed), (r, y, heights[r]));
    }
    for (r, gap) in gaps.iter().enumerate() {
        draw_gap(
            &mut canvas,
            &mut grid,
            gap,
            (tops[r] + heights[r], usize::from(starts[r + 1])),
        );
    }
    grid.paint(&mut canvas);
    let rows = Rows {
        tops: &tops,
        heights: &heights,
    };
    for (s, sub) in graph.subgraphs().iter().enumerate() {
        frame_subgraph(&mut canvas, sub.title(), (&layered, &placed, &bands), (s, &rows));
    }
    canvas
}

/// Where the rows of boxes are: top and height of each.
struct Rows<'a> {
    tops: &'a [usize],
    heights: &'a [usize],
}

/// True for every row where a subgraph starts (its frame needs a line above the heads).
fn frame_starts(graph: &Graph, layered: &Layered, bands: &[usize]) -> Vec<bool> {
    let mut starts = vec![false; layered.rows.len() + 1];
    for s in 0..graph.subgraphs().len() {
        if let Some((first, _)) = row_span(layered, bands, s + 1) {
            starts[first] = true;
        }
    }
    starts
}

/// The top screen row of every row of boxes.
fn row_tops(gaps: &[Gap], heights: &[usize], starts: &[bool]) -> Vec<usize> {
    let mut tops = vec![usize::from(starts[0])];
    for (r, gap) in gaps.iter().enumerate() {
        let last = tops[r];
        tops.push(last + heights[r] + gap.height() + usize::from(starts[r + 1]));
    }
    tops
}

/// The frame of subgraph `at.0`: around its band, from above its first
/// row's heads to the line under its last row.
fn frame_subgraph(canvas: &mut Canvas, title: &str, layout: (&Layered, &Placed, &[usize]), at: (usize, &Rows)) {
    let (layered, placed, bands) = layout;
    let (s, rows) = at;
    let (Some((first, last)), Some((x0, x1))) = (row_span(layered, bands, s + 1), placed.band(s)) else {
        return;
    };
    let top = rows.tops[first]
        - if first == 0 {
            1
        } else {
            2
        };
    let bottom = rows.tops[last] + rows.heights[last];
    draw_frame(canvas, title, (x0 - FRAME, top), (x1 + FRAME, bottom));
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
