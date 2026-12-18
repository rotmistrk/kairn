//! Rows for the slots of each column when a graph is drawn left to right:
//! boxes stacked with one row between, each column centred against the tallest.

use super::layered::Layered;
use super::model::Graph;
use super::place::pack;
use super::placed::Placed;
use super::slot::Slot;

/// Rows between two boxes of a column.
const GAP: usize = 1;
/// Rows of a box.
pub const BOX_ROWS: usize = 3;
/// Extra rows of a box an arrow going back joins, so it joins off the middle row.
const BACK_ROOM: usize = 2;

/// Height of slot `slot`.
fn slot_height(layered: &Layered, slot: usize) -> usize {
    if layered.slots[slot] == Slot::Pass {
        return 1;
    }
    let back = layered
        .segments
        .iter()
        .any(|s| s.reversed && (s.upper == slot || s.lower == slot));
    BOX_ROWS
        + if back {
            BACK_ROOM
        } else {
            0
        }
}

/// Place every slot: `center` is the middle row, `boxw` the box height.
pub fn place_lr(_graph: &Graph, layered: &Layered) -> Placed {
    let height: Vec<usize> = (0..layered.slots.len()).map(|s| slot_height(layered, s)).collect();
    let center = pack(layered, &height, GAP);
    Placed {
        center,
        width: height.clone(),
        boxw: height,
    }
}
