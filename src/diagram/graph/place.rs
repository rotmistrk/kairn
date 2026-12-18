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

/// Width of slot `slot`: a box, room for the label right of its arrow head, or one cell.
fn slot_width(graph: &Graph, layered: &Layered, slot: usize) -> usize {
    let Slot::Node(n) = layered.slots[slot] else {
        return 1;
    };
    let label = layered
        .segments
        .iter()
        .filter(|s| s.lower == slot && s.last)
        .map(|s| text_width(&arrow_label(graph, s.edge)))
        .max()
        .unwrap_or(0);
    let for_label = if label == 0 {
        0
    } else {
        2 * label + 5
    };
    box_width(graph.nodes()[n].label()).max(for_label)
}

/// Place every slot.
pub fn place(graph: &Graph, layered: &Layered) -> Placed {
    let width: Vec<usize> = (0..layered.slots.len())
        .map(|s| slot_width(graph, layered, s))
        .collect();
    let row_width = |row: &Vec<usize>| -> usize {
        row.iter().map(|s| width[*s]).sum::<usize>() + GAP * row.len().saturating_sub(1)
    };
    let widest = layered.rows.iter().map(row_width).max().unwrap_or(0);
    let mut center = vec![0; layered.slots.len()];
    for row in &layered.rows {
        let mut x = (widest - row_width(row)) / 2;
        for &s in row {
            center[s] = x + width[s] / 2;
            x += width[s] + GAP;
        }
    }
    Placed { center, width }
}
