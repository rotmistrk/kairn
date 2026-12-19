//! The arrows between two rows of a layered graph. The pieces into one place
//! below share a track (a screen row) for their horizontal line; lines that
//! would overlap get different tracks.

use super::gap_group::Group;
use super::gap_input::GapInput;
use super::gap_upper::Upper;
use std::collections::BTreeMap;

use super::end::End;
use super::mark::{Mark, Toward};
use super::place::end_text;
use super::ports::{marks_at, port_points};
use super::segment::Segment;
use super::slot::Slot;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;
use crate::diagram::route::LineGrid;

/// Everything between row `r` and the next.
pub struct Gap {
    pub(super) groups: Vec<Group>,
    pub(super) tracks: usize,
    /// Extra columns before the tracks (left to right: room for a frame's right line).
    pub(super) pad: usize,
}

impl Gap {
    pub fn new(input: &GapInput, r: usize) -> Self {
        let mut groups: Vec<Group> = Vec::new();
        let pieces = input
            .layered
            .segments
            .iter()
            .filter(|s| input.layered.rows[r].contains(&s.upper));
        let band = row_height(input, r);
        let ports = row_ports(input, r);
        for seg in pieces {
            add_piece(&mut groups, input, (seg, &ports), band);
        }
        let tracks = assign_tracks(&mut groups);
        Self { groups, tracks, pad: 0 }
    }

    /// Screen rows the gap takes.
    pub fn height(&self) -> usize {
        self.tracks + 2
    }
}

/// Rows of row `r`: its tallest box.
pub fn row_height(input: &GapInput, r: usize) -> usize {
    input.layered.rows[r]
        .iter()
        .map(|&s| input.placed.box_along(s))
        .max()
        .unwrap_or(1)
}

/// The port points of the boxes of row `r` that have marks of two kinds or more.
fn row_ports(input: &GapInput, r: usize) -> BTreeMap<(usize, Mark), usize> {
    let mut out = BTreeMap::new();
    for &slot in &input.layered.rows[r] {
        let marks = marks_at(input.graph, input.layered, slot);
        if marks.len() < 2 {
            continue;
        }
        let mut reach: BTreeMap<Mark, Vec<usize>> = BTreeMap::new();
        for seg in input.layered.segments.iter().filter(|s| s.upper == slot && !s.reversed) {
            let mark = seg
                .upper_end
                .map_or(Mark::None, |e| input.graph.edges()[seg.edge].mark(e));
            reach.entry(mark).or_default().push(input.placed.center(seg.lower));
        }
        for (mark, x) in port_points(input.placed, slot, &reach) {
            out.insert((slot, mark), x);
        }
    }
    out
}

fn add_piece(
    groups: &mut Vec<Group>,
    input: &GapInput,
    piece: (&Segment, &BTreeMap<(usize, Mark), usize>),
    band: usize,
) {
    let (seg, ports) = piece;
    let (graph, layered, placed) = (input.graph, input.layered, input.placed);
    let edge = &graph.edges()[seg.edge];
    let at_end = |end: Option<End>| {
        end.map_or((Mark::None, String::new()), |e| {
            (edge.mark(e), end_text(graph, seg.edge, e))
        })
    };
    let (mark, label) = at_end(seg.upper_end);
    let upper = Upper {
        slot: seg.upper,
        x: ports
            .get(&(seg.upper, mark))
            .copied()
            .filter(|_| !seg.reversed)
            .unwrap_or_else(|| placed.attach(seg.upper, seg.reversed)),
        style: edge.style(),
        node: matches!(layered.slots[seg.upper], Slot::Node(_)),
        drop: band - placed.box_along(seg.upper).min(band),
        mark,
        label,
    };
    let lower_x = placed.attach(seg.lower, seg.reversed);
    let lower_node = matches!(layered.slots[seg.lower], Slot::Node(_));
    let g = group_for(groups, (seg.lower, lower_x), lower_node);
    g.span = (g.span.0.min(upper.x), g.span.1.max(upper.x));
    let (mark, label) = at_end(seg.lower_end);
    if g.mark == Mark::None {
        g.mark = mark;
    }
    g.join_label(&label);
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
                mark: Mark::None,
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
/// `extra`: rows added before the heads (room for a frame's top line).
pub fn draw_gap(canvas: &mut Canvas, grid: &mut LineGrid, gap: &Gap, rows: (usize, usize)) {
    let (y, extra) = rows;
    let head_row = y + 1 + gap.tracks + extra;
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

/// From the box above (its border, or a mark under it) down to the turn.
fn draw_upper(canvas: &mut Canvas, grid: &mut LineGrid, u: &Upper, rows: (usize, usize)) {
    let (y, turn) = rows;
    let bottom = y - 1 - u.drop;
    grid.set_style(u.style);
    match u.mark.ch(Toward::Up) {
        Some(ch) => canvas.put(u.x, bottom + 1, ch, Role::Head),
        None if u.node => canvas.put(u.x, bottom, '┬', Role::Frame),
        None => {}
    }
    canvas.text(u.x + 2, bottom + 1, &u.label, Role::Label);
    grid.vertical(u.x, bottom, turn);
}

/// From the turn down onto the head, the box border, or the pass line below.
fn draw_lower(canvas: &mut Canvas, grid: &mut LineGrid, g: &Group, rows: (usize, usize)) {
    let (turn, head_row) = rows;
    grid.vertical(g.lower_x, turn, head_row);
    if let Some(ch) = g.mark.ch(Toward::Down) {
        canvas.put(g.lower_x, head_row, ch, Role::Head);
    } else if g.node {
        canvas.put(g.lower_x, head_row + 1, '┴', Role::Frame);
    } else {
        grid.vertical(g.lower_x, head_row, head_row + 1);
    }
    canvas.text(g.lower_x + 2, head_row, &g.label, Role::Label);
}
