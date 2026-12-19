//! The arrows between two columns of a left-to-right graph: the transposed
//! drawing of a gap. Tracks are columns; the label sits above the arrow's
//! last stretch, before its head.

use super::gap_group::Group;
use super::gap_upper::Upper;
use super::layered::Layered;
use super::mark::Toward;
use super::model::Graph;
use super::node_box::box_size;
use super::render_gap::Gap;
use super::render_lr::{column_width, gap_widths};
use super::slot::Slot;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;
use crate::diagram::route::LineGrid;
use crate::diagram::width::text_width;

pub use super::columns::Columns;

impl Columns {
    /// Columns for `layered` with `gaps` between them, the first at column `start`.
    pub fn new(graph: &Graph, layered: &Layered, gaps: &[Gap], start: usize) -> Self {
        let width: Vec<usize> = (0..layered.rows.len())
            .map(|r| column_width(graph, layered, r))
            .collect();
        let between = gap_widths(gaps);
        let mut left = vec![start; width.len()];
        for r in 1..width.len() {
            left[r] = left[r - 1] + width[r - 1] + between[r - 1];
        }
        let mut right_of = vec![0; layered.slots.len()];
        for (r, row) in layered.rows.iter().enumerate() {
            for &s in row {
                right_of[s] = match layered.slots[s] {
                    Slot::Node(n) => left[r] + box_size(&graph.nodes()[n]).0 - 1,
                    Slot::Pass => left[r] + width[r] - 1,
                };
            }
        }
        Columns::from_parts(left, width, right_of)
    }
}

/// Columns of the stretch before the heads: room for the longest label.
fn run(gap: &Gap) -> usize {
    gap.groups.iter().map(|g| text_width(&g.label)).max().unwrap_or(0) + 3
}

/// Columns of the stub after the boxes: room for the texts at the arrows' start.
fn stub(gap: &Gap) -> usize {
    let start = gap
        .groups
        .iter()
        .flat_map(|g| g.uppers.iter().map(|u| text_width(&u.label)));
    let base = match start.max().unwrap_or(0) {
        0 => 1,
        w => w + 3,
    };
    base + gap.pad
}

/// Columns a gap takes: the stub, the tracks, the run, the heads.
pub fn gap_width(gap: &Gap) -> usize {
    stub(gap) + gap.tracks + run(gap) + 1
}

/// Draw the arrows of `gap` after column `at.0`.
pub fn draw_gap_lr(canvas: &mut Canvas, grid: &mut LineGrid, gap: &Gap, at: (usize, &Columns)) {
    let (r, cols) = at;
    let first_track = cols.right(r) + 1 + stub(gap);
    let head_col = cols.left(r + 1) - 1;
    // One column after the last track, so a label does not touch a track line.
    let label_col = first_track + gap.tracks + 1;
    for g in &gap.groups {
        let turn = g.track.map_or(head_col - 1, |t| first_track + t);
        for u in &g.uppers {
            draw_start(canvas, grid, u, (cols.right_of(u.slot), turn));
        }
        if g.track.is_some() {
            grid.vertical(turn, g.span.0, g.span.1);
        }
        draw_end(canvas, grid, g, (turn, head_col));
        canvas.text(label_col, g.lower_x.saturating_sub(1), &g.label, Role::Label);
    }
}

/// From the box on the left (its border, or a mark after it) to the turn;
/// the text at the start sits on the arrow after the mark.
fn draw_start(canvas: &mut Canvas, grid: &mut LineGrid, u: &Upper, cols: (usize, usize)) {
    let (from, turn) = cols;
    grid.set_style(u.style);
    match u.mark.ch(Toward::Left) {
        Some(ch) => canvas.put(from + 1, u.x, ch, Role::Head),
        None if u.node => canvas.put(from, u.x, '├', Role::Frame),
        None => {}
    }
    canvas.text(from + 3, u.x, &u.label, Role::Label);
    grid.horizontal(u.x, from, turn);
}

/// From the turn onto the mark, the box border, or the pass line on the right.
fn draw_end(canvas: &mut Canvas, grid: &mut LineGrid, g: &Group, cols: (usize, usize)) {
    let (turn, head_col) = cols;
    grid.horizontal(g.lower_x, turn, head_col);
    if let Some(ch) = g.mark.ch(Toward::Right) {
        canvas.put(head_col, g.lower_x, ch, Role::Head);
    } else if g.node {
        canvas.put(head_col + 1, g.lower_x, '┤', Role::Frame);
    } else {
        grid.horizontal(g.lower_x, head_col, head_col + 1);
    }
}
