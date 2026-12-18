//! Columns for the slots of each row: packed left to right, each row
//! centred under the widest one.

use super::layered::Layered;
use super::model::Graph;
use super::placed::Placed;
use super::slot::Slot;
use crate::diagram::width::text_width;

/// Cells between two slots of a row.
const GAP: usize = 3;
/// Longest label shown on an arrow, in cells.
pub const MAX_LABEL: usize = 12;

/// Cells a node's box takes: label, a space and a border on each side.
pub fn box_width(label: &str) -> usize {
    text_width(label) + 4
}

/// The label of arrow `edge`, cut to [`MAX_LABEL`] cells with `…`.
pub fn arrow_label(graph: &Graph, edge: usize) -> String {
    let label = graph.edges()[edge].label();
    if text_width(label) <= MAX_LABEL {
        return label.to_string();
    }
    let mut out = String::new();
    for ch in label.chars() {
        if text_width(&out) + text_width(ch.encode_utf8(&mut [0; 4])) >= MAX_LABEL {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

/// Extra width of a box an arrow going up joins, so it joins away from the centre.
const UP_ROOM: usize = 4;

/// Width of the box of slot `slot` (1 for a pass slot).
pub(super) fn slot_box(graph: &Graph, layered: &Layered, slot: usize) -> usize {
    let Slot::Node(n) = layered.slots[slot] else {
        return 1;
    };
    let up = layered
        .segments
        .iter()
        .any(|s| s.reversed && (s.upper == slot || s.lower == slot));
    box_width(graph.nodes()[n].label())
        + if up {
            UP_ROOM
        } else {
            0
        }
}

/// Width of slot `slot`: its box, or room for the label right of its arrow head.
fn slot_width(graph: &Graph, layered: &Layered, slot: usize, boxw: usize) -> usize {
    if layered.slots[slot] == Slot::Pass {
        return 1;
    }
    let label = layered
        .segments
        .iter()
        .filter(|s| s.lower == slot && s.at_end && !s.reversed)
        .map(|s| text_width(&arrow_label(graph, s.edge)))
        .max()
        .unwrap_or(0);
    let for_label = if label == 0 {
        0
    } else {
        2 * label + 5
    };
    boxw.max(for_label)
}

/// Centres across the rows: each row's slots (sizes `size`, `gap` apart)
/// packed in order, every row centred against the longest.
pub(super) fn pack(layered: &Layered, size: &[usize], gap: usize) -> Vec<usize> {
    let row_len =
        |row: &Vec<usize>| -> usize { row.iter().map(|s| size[*s]).sum::<usize>() + gap * row.len().saturating_sub(1) };
    let longest = layered.rows.iter().map(row_len).max().unwrap_or(0);
    let mut center = vec![0; layered.slots.len()];
    for row in &layered.rows {
        let mut at = (longest - row_len(row)) / 2;
        for &s in row {
            center[s] = at + size[s] / 2;
            at += size[s] + gap;
        }
    }
    center
}

/// Place every slot.
pub fn place(graph: &Graph, layered: &Layered) -> Placed {
    let boxw: Vec<usize> = (0..layered.slots.len()).map(|s| slot_box(graph, layered, s)).collect();
    let width: Vec<usize> = (0..layered.slots.len())
        .map(|s| slot_width(graph, layered, s, boxw[s]))
        .collect();
    let center = pack(layered, &width, GAP);
    Placed { center, width, boxw }
}
