//! Columns for the slots of each row: packed left to right, each row
//! centred under the widest one.

use super::end::End;
use super::layered::Layered;
use super::model::Graph;
use super::node_box::box_size;
use super::placed::Placed;
use super::ports::{marks_at, room_for};
use super::slot::Slot;
use crate::diagram::width::text_width;

/// Cells between two slots of a row.
const GAP: usize = 3;
/// Longest text shown at an arrow's end, in cells.
pub const MAX_LABEL: usize = 12;
/// Extra width of a box an arrow going up joins, so it joins away from the centre.
const UP_ROOM: usize = 4;

/// `text` cut to [`MAX_LABEL`] cells, with `…` when it was longer.
fn cut(text: &str) -> String {
    if text_width(text) <= MAX_LABEL {
        return text.to_string();
    }
    let mut out = String::new();
    for ch in text.chars() {
        if text_width(&out) + text_width(ch.encode_utf8(&mut [0; 4])) >= MAX_LABEL {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

/// What is written at `end` of arrow `edge`: its own text and (at `to`)
/// the label, each cut to [`MAX_LABEL`] cells.
pub fn end_text(graph: &Graph, edge: usize, end: End) -> String {
    let e = &graph.edges()[edge];
    let label = if end == End::To {
        e.label()
    } else {
        ""
    };
    [cut(e.own_text(end)), cut(label)]
        .into_iter()
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Cells a port keeps from the corners of its box.
const MARGIN: usize = 2;

/// The widest text at the start of an arrow leaving `slot` (written right of its mark).
fn upper_text(graph: &Graph, layered: &Layered, slot: usize) -> usize {
    let starts = layered.segments.iter().filter(|s| s.upper == slot);
    let texts = starts.filter_map(|s| s.upper_end.map(|e| text_width(&end_text(graph, s.edge, e))));
    texts.max().unwrap_or(0)
}

/// Size of the box of slot `slot` (1 by 1 for a pass slot), wider when an
/// arrow going up joins it.
fn slot_box(graph: &Graph, layered: &Layered, slot: usize) -> (usize, usize) {
    let Slot::Node(n) = layered.slots[slot] else {
        return (1, 1);
    };
    let up = layered
        .segments
        .iter()
        .any(|s| s.reversed && (s.upper == slot || s.lower == slot));
    let (w, h) = box_size(&graph.nodes()[n]);
    let step = upper_text(graph, layered, slot) + 3;
    let ports = room_for(marks_at(graph, layered, slot).len(), step, MARGIN);
    (
        (w + if up {
            UP_ROOM
        } else {
            0
        })
        .max(ports),
        h,
    )
}

/// Width of slot `slot`: its box, or room for the texts right of the arrow
/// ends that touch it.
fn slot_width(graph: &Graph, layered: &Layered, slot: usize, boxw: usize) -> usize {
    if layered.slots[slot] == Slot::Pass {
        return 1;
    }
    let ends = layered
        .segments
        .iter()
        .filter_map(|s| match (s.lower == slot, s.upper == slot) {
            (true, _) => s.lower_end.map(|e| (s.edge, e)),
            (_, true) => s.upper_end.map(|e| (s.edge, e)),
            _ => None,
        });
    let text = ends
        .map(|(edge, end)| text_width(&end_text(graph, edge, end)))
        .max()
        .unwrap_or(0);
    let for_text = if text == 0 {
        0
    } else {
        2 * text + 5
    };
    boxw.max(for_text)
}

/// Room between a band and its frame: a blank and the frame line.
pub const FRAME: usize = 2;

/// Room a row's slots of band `b` take: their sizes and the gaps between them.
fn row_len(row: &[usize], b: usize, layout: (&[usize], &[usize], usize)) -> usize {
    let (size, bands, gap) = layout;
    let in_band: Vec<usize> = row.iter().copied().filter(|s| bands[*s] == b).collect();
    in_band.iter().map(|s| size[*s]).sum::<usize>() + gap * in_band.len().saturating_sub(1)
}

/// First and last point of every band: as wide as its widest row, framed
/// bands with [`FRAME`] on each side, `gap` between bands. An empty band
/// gets an empty span `(1, 0)`.
fn band_spans(layered: &Layered, layout: (&[usize], &[usize], usize)) -> Vec<(usize, usize)> {
    let (_, bands, gap) = layout;
    let count = bands.iter().max().map_or(1, |m| m + 1);
    let mut spans = vec![(1, 0); count];
    let mut at = 0;
    for (b, span) in spans.iter_mut().enumerate() {
        let width = layered.rows.iter().map(|r| row_len(r, b, layout)).max().unwrap_or(0);
        if width == 0 {
            continue;
        }
        let room = if b > 0 {
            FRAME
        } else {
            0
        };
        at += room;
        *span = (at, at + width - 1);
        at += width + room + gap;
    }
    spans
}

/// Centres across the rows, and the extent of every band. Every band takes
/// the room of its widest row and each row is centred in its band (without
/// subgraphs: one band, rows centred against the longest). A slot's centre
/// is `sizes.1` past its start.
pub(super) fn pack(
    layered: &Layered,
    sizes: (&[usize], &[usize]),
    gap: usize,
    bands: &[usize],
) -> (Vec<usize>, Vec<(usize, usize)>) {
    let (size, anchor) = sizes;
    let layout = (size, bands, gap);
    let spans = band_spans(layered, layout);
    let mut center = vec![0; layered.slots.len()];
    for row in &layered.rows {
        for (b, span) in spans.iter().enumerate() {
            let mut x = span.0 + (span.1 + 1 - span.0).saturating_sub(row_len(row, b, layout)) / 2;
            for &s in row.iter().filter(|s| bands[**s] == b) {
                center[s] = x + anchor[s];
                x += size[s] + gap;
            }
        }
    }
    (center, spans)
}

/// Place every slot (top to bottom: across is columns, along is rows).
pub fn place(graph: &Graph, layered: &Layered, bands: &[usize]) -> Placed {
    let boxes: Vec<(usize, usize)> = (0..layered.slots.len()).map(|s| slot_box(graph, layered, s)).collect();
    let width: Vec<usize> = (0..layered.slots.len())
        .map(|s| slot_width(graph, layered, s, boxes[s].0))
        .collect();
    let anchor: Vec<usize> = boxes.iter().map(|b| b.0 / 2).collect();
    let half: Vec<usize> = width.iter().map(|w| w / 2).collect();
    let (center, spans) = pack(layered, (&width, &half), GAP, bands);
    Placed {
        center,
        width,
        boxw: boxes.iter().map(|b| b.0).collect(),
        along: boxes.iter().map(|b| b.1).collect(),
        anchor,
        margin: MARGIN,
        avoid: Vec::new(),
        bands: spans,
    }
}
