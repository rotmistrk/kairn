//! The arrows between two rows of a layered graph. The pieces into one place
//! below share a track (a screen row) for their horizontal line; lines that
//! would overlap get different tracks.

use super::gap_group::Group;
use super::gap_input::GapInput;
use super::gap_upper::Upper;
use super::place::arrow_label;
use super::segment::Segment;
use super::slot::Slot;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;
use crate::diagram::route::LineGrid;

/// Everything between row `r` and the next.
pub struct Gap {
    pub(super) groups: Vec<Group>,
    pub(super) tracks: usize,
}

impl Gap {
    pub fn new(input: &GapInput, r: usize) -> Self {
        let mut groups: Vec<Group> = Vec::new();
        let pieces = input
            .layered
            .segments
            .iter()
            .filter(|s| input.layered.rows[r].contains(&s.upper));
        for seg in pieces {
            add_piece(&mut groups, input, seg);
        }
        let tracks = assign_tracks(&mut groups);
        Self { groups, tracks }
    }

    /// Screen rows the gap takes.
    pub fn height(&self) -> usize {
        self.tracks + 2
    }
}

fn add_piece(groups: &mut Vec<Group>, input: &GapInput, seg: &Segment) {
    let (graph, layered, placed) = (input.graph, input.layered, input.placed);
    let edge = &graph.edges()[seg.edge];
    let label = if seg.at_end {
        arrow_label(graph, seg.edge)
    } else {
        String::new()
    };
    let upper = Upper {
        slot: seg.upper,
        x: placed.attach(seg.upper, seg.reversed),
        style: edge.style(),
        node: matches!(layered.slots[seg.upper], Slot::Node(_)),
        head: seg.head_up,
        label: if seg.reversed {
            label.clone()
        } else {
            String::new()
        },
    };
    let lower_x = placed.attach(seg.lower, seg.reversed);
    let lower_node = matches!(layered.slots[seg.lower], Slot::Node(_));
    let g = group_for(groups, (seg.lower, lower_x), lower_node);
    g.span = (g.span.0.min(upper.x), g.span.1.max(upper.x));
    g.head |= seg.head_down;
    if !seg.reversed {
        g.join_label(&label);
    }
    g.uppers.push(upper);
}

/// The group of the pieces into slot `lower.0` at column `lower.1`, new if none yet.
fn group_for(groups: &mut Vec<Group>, lower: (usize, usize), node: bool) -> &mut Group {
    let at = groups.iter().position(|g| (g.lower, g.lower_x) == lower);
    let i = match at {
        Some(i) => i,
        None => {
            groups.push(Group {
                lower: lower.0,
                lower_x: lower.1,
                uppers: Vec::new(),
                span: (lower.1, lower.1),
                track: None,
                head: false,
                node,
                label: String::new(),
            });
            groups.len() - 1
        }
    };
    &mut groups[i]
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
    let from = |g: &Group, x: usize| g.uppers.iter().any(|u| u.x == x);
    end + 1 < start || (end == start && from(prev, end) && from(next, start))
}

/// Draw the arrows of `gap` below a row of boxes ending at screen row `y`
/// (exclusive). Boxes are drawn already: marks on their borders stay.
pub fn draw_gap(canvas: &mut Canvas, grid: &mut LineGrid, gap: &Gap, y: usize) {
    let head_row = y + 1 + gap.tracks;
    for g in &gap.groups {
        let turn = g.track.map_or(head_row - 1, |t| y + 1 + t);
        for u in &g.uppers {
            draw_upper(canvas, grid, u, (y, turn));
        }
        if g.track.is_some() {
            grid.horizontal(turn, g.span.0, g.span.1);
        }
        draw_lower(canvas, grid, g, (turn, head_row));
    }
}

/// From the box above (its border, or a head under it) down to the turn.
fn draw_upper(canvas: &mut Canvas, grid: &mut LineGrid, u: &Upper, rows: (usize, usize)) {
    let (y, turn) = rows;
    grid.set_style(u.style);
    if u.head {
        canvas.put(u.x, y, '▲', Role::Head);
        canvas.text(u.x + 2, y, &u.label, Role::Label);
    } else if u.node {
        canvas.put(u.x, y - 1, '┬', Role::Frame);
    }
    grid.vertical(u.x, y - 1, turn);
}

/// From the turn down onto the head, the box border, or the pass line below.
fn draw_lower(canvas: &mut Canvas, grid: &mut LineGrid, g: &Group, rows: (usize, usize)) {
    let (turn, head_row) = rows;
    grid.vertical(g.lower_x, turn, head_row);
    if g.head {
        canvas.put(g.lower_x, head_row, '▼', Role::Head);
    } else if g.node {
        canvas.put(g.lower_x, head_row + 1, '┴', Role::Frame);
    } else {
        grid.vertical(g.lower_x, head_row, head_row + 1);
    }
    canvas.text(g.lower_x + 2, head_row, &g.label, Role::Label);
}
