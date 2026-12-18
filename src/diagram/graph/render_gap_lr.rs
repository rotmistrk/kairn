//! The arrows between two columns of a left-to-right graph: the transposed
//! drawing of a gap. Tracks are columns; the label sits above the arrow's
//! last stretch, before its head.

use super::layered::Layered;
use super::model::Graph;
use super::place::box_width;
use super::render_gap::Gap;
use super::render_lr::{column_width, gap_widths};
use super::slot::Slot;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;
use crate::diagram::route::LineGrid;
use crate::diagram::width::text_width;

pub use super::columns::Columns;

impl Columns {
    /// Columns for `layered` with `gaps` between them.
    pub fn new(graph: &Graph, layered: &Layered, gaps: &[Gap]) -> Self {
        let width: Vec<usize> = (0..layered.rows.len())
            .map(|r| column_width(graph, layered, r))
            .collect();
        let between = gap_widths(gaps);
        let mut left = vec![0; width.len()];
        for r in 1..width.len() {
            left[r] = left[r - 1] + width[r - 1] + between[r - 1];
        }
        let mut right_of = vec![0; layered.slots.len()];
        for (r, row) in layered.rows.iter().enumerate() {
            for &s in row {
                right_of[s] = match layered.slots[s] {
                    Slot::Node(n) => left[r] + box_width(graph.nodes()[n].label()) - 1,
                    Slot::Pass => left[r] + width[r] - 1,
                };
            }
        }
        Columns::from_parts(left, width, right_of)
    }
}

/// Columns of the stretch before the heads: room for the longest label.
fn run(gap: &Gap) -> usize {
    let labels = gap.groups.iter().map(|g| text_width(&g.label));
    let up = gap
        .groups
        .iter()
        .flat_map(|g| g.uppers.iter().map(|u| text_width(&u.label)));
    labels.chain(up).max().unwrap_or(0) + 3
}

/// Columns a gap takes: a stub, the tracks, the run, the heads.
pub fn gap_width(gap: &Gap) -> usize {
    1 + gap.tracks + run(gap) + 1
}

/// Draw the arrows of `gap` after column `at.0`.
pub fn draw_gap_lr(canvas: &mut Canvas, grid: &mut LineGrid, gap: &Gap, at: (usize, &Columns)) {
    let (r, cols) = at;
    let stub = cols.right(r) + 1;
    let head_col = cols.left(r + 1) - 1;
    // One column after the last track, so a label does not touch a track line.
    let label_col = stub + 2 + gap.tracks;
    for g in &gap.groups {
        let turn = g.track.map_or(head_col - 1, |t| stub + 1 + t);
        for u in &g.uppers {
            let from = cols.right_of(u.slot);
            grid.set_style(u.style);
            if u.head {
                canvas.put(from + 1, u.x, '◀', Role::Head);
                canvas.text(label_col, u.x.saturating_sub(1), &u.label, Role::Label);
            } else if u.node {
                canvas.put(from, u.x, '├', Role::Frame);
            }
            grid.horizontal(u.x, from, turn);
        }
        if g.track.is_some() {
            grid.vertical(turn, g.span.0, g.span.1);
        }
        grid.horizontal(g.lower_x, turn, head_col);
        if g.head {
            canvas.put(head_col, g.lower_x, '▶', Role::Head);
        } else if g.node {
            canvas.put(head_col + 1, g.lower_x, '┤', Role::Frame);
        } else {
            grid.horizontal(g.lower_x, head_col, head_col + 1);
        }
        canvas.text(label_col, g.lower_x.saturating_sub(1), &g.label, Role::Label);
    }
}
