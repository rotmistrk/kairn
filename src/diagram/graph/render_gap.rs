//! The arrows between two rows of a layered graph. Each target gets a track
//! (a screen row) for the line that gathers its arrows; targets whose lines
//! would overlap get different tracks.

use super::gap_group::Group;
use super::layered::Layered;
use super::model::Graph;
use super::place::arrow_label;
use super::placed::Placed;
use super::slot::Slot;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;
use crate::diagram::route::LineGrid;

/// Everything between row `r` and the next.
pub struct Gap {
    groups: Vec<Group>,
    tracks: usize,
}

impl Gap {
    pub fn new(graph: &Graph, layered: &Layered, placed: &Placed, r: usize) -> Self {
        let mut groups: Vec<Group> = Vec::new();
        for seg in layered.segments.iter().filter(|s| layered.rows[r].contains(&s.upper)) {
            let ux = placed.center(seg.upper);
            if let Some(g) = groups.iter_mut().find(|g| g.lower == seg.lower) {
                g.uppers.push(ux);
                g.span = (g.span.0.min(ux), g.span.1.max(ux));
                continue;
            }
            let lx = placed.center(seg.lower);
            groups.push(Group {
                lower: seg.lower,
                lower_x: lx,
                uppers: vec![ux],
                span: (ux.min(lx), ux.max(lx)),
                track: None,
                head: matches!(layered.slots[seg.lower], Slot::Node(_)),
                label: if seg.last {
                    arrow_label(graph, seg.edge)
                } else {
                    String::new()
                },
            });
        }
        let tracks = assign_tracks(&mut groups);
        Self { groups, tracks }
    }
}

/// Give each group with a horizontal line a track; overlapping lines get different ones.
fn assign_tracks(groups: &mut [Group]) -> usize {
    let mut order: Vec<usize> = (0..groups.len())
        .filter(|&i| groups[i].span.0 < groups[i].span.1)
        .collect();
    order.sort_by_key(|&i| groups[i].span);
    // Per track: the group whose line ends rightmost on it.
    let mut last: Vec<usize> = Vec::new();
    for i in order {
        let free = last.iter().position(|&j| fits_after(&groups[j], &groups[i]));
        let track = match free {
            Some(t) => t,
            None => {
                last.push(i);
                last.len() - 1
            }
        };
        last[track] = i;
        groups[i].track = Some(track);
    }
    last.len()
}

/// `next` can go on the same track after `prev`: a gap between their lines,
/// or they meet only at a source both come from (a fan-out: `┌──┴──┐`).
fn fits_after(prev: &Group, next: &Group) -> bool {
    let (end, start) = (prev.span.1, next.span.0);
    end + 1 < start || (end == start && prev.uppers.contains(&end) && next.uppers.contains(&start))
}

/// Draw the arrows of `gap` below a row of boxes ending at screen row `y`
/// (exclusive); returns the rows the gap takes.
pub fn draw_gap(canvas: &mut Canvas, grid: &mut LineGrid, gap: &Gap, y: usize) -> usize {
    let head_row = y + 1 + gap.tracks;
    for g in &gap.groups {
        let turn = g.track.map_or(head_row - 1, |t| y + 1 + t);
        // From the box border (its `┬` is on the canvas) down to the turn.
        for &ux in &g.uppers {
            grid.vertical(ux, y - 1, turn);
        }
        if g.track.is_some() {
            grid.horizontal(turn, g.span.0, g.span.1);
        }
        // Down onto the head (on the canvas) or into the pass line below.
        grid.vertical(g.lower_x, turn, head_row);
        if g.head {
            canvas.put(g.lower_x, head_row, '▼', Role::Head);
            canvas.text(g.lower_x + 2, head_row, &g.label, Role::Label);
        } else {
            grid.vertical(g.lower_x, head_row, head_row + 1);
        }
    }
    gap.tracks + 2
}
