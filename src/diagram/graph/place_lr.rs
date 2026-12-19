//! Rows for the slots of each column when a graph is drawn left to right:
//! boxes stacked with one row between, each column centred against the tallest.

use super::layered::Layered;
use super::model::Graph;
use super::node_box::{box_size, separator_rows};
use super::place::pack;
use super::placed::Placed;
use super::ports::{marks_at, room_for};
use super::slot::Slot;

/// Rows between two boxes of a column.
const GAP: usize = 1;
/// Extra rows of a box an arrow going back joins, so it joins off the middle row.
const BACK_ROOM: usize = 2;

/// Rows a port keeps from the corners of its box.
const MARGIN: usize = 1;

/// Height and width of the box of slot `slot` (1 by 1 for a pass slot).
fn slot_box(graph: &Graph, layered: &Layered, slot: usize) -> (usize, usize) {
    let Slot::Node(n) = layered.slots[slot] else {
        return (1, 1);
    };
    let back = layered
        .segments
        .iter()
        .any(|s| s.reversed && (s.upper == slot || s.lower == slot));
    let (w, h) = box_size(&graph.nodes()[n]);
    let ports = room_for(marks_at(graph, layered, slot).len(), 2, MARGIN);
    (
        (h + if back {
            BACK_ROOM
        } else {
            0
        })
        .max(ports),
        w,
    )
}

/// Place every slot: across is rows (`center` is the middle row), along is columns.
pub fn place_lr(graph: &Graph, layered: &Layered, bands: &[usize]) -> Placed {
    let boxes: Vec<(usize, usize)> = (0..layered.slots.len()).map(|s| slot_box(graph, layered, s)).collect();
    let height: Vec<usize> = boxes.iter().map(|b| b.0).collect();
    let anchor: Vec<usize> = (0..layered.slots.len())
        .map(|s| anchor_of(graph, layered, s, height[s]))
        .collect();
    let (center, spans) = pack(layered, (&height, &anchor), GAP, bands);
    let avoid = (0..layered.slots.len())
        .map(|s| match layered.slots[s] {
            Slot::Node(n) => separator_rows(&graph.nodes()[n])
                .iter()
                .map(|r| center[s] - anchor[s] + r)
                .collect(),
            Slot::Pass => Vec::new(),
        })
        .collect();
    Placed {
        center,
        width: height.clone(),
        boxw: height,
        along: boxes.iter().map(|b| b.1).collect(),
        anchor,
        margin: MARGIN,
        avoid,
        bands: spans,
    }
}

/// Row (in the box) arrows join: the label row of a box with compartments, else the middle.
fn anchor_of(graph: &Graph, layered: &Layered, slot: usize, height: usize) -> usize {
    match layered.slots[slot] {
        Slot::Node(n) if !separator_rows(&graph.nodes()[n]).is_empty() => 1,
        _ => height / 2,
    }
}
