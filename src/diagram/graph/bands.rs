//! Subgraph bands: every slot belongs to band 0 (no subgraph) or to band
//! `s + 1` for subgraph `s`. A band keeps the same place across every row,
//! so a subgraph's frame holds only its own boxes.

use super::layered::Layered;
use super::layers::layer;
use super::model::Graph;
use super::order::order;
use super::slot::Slot;

/// Band of every slot. A pass line is in a subgraph's band when both ends
/// of its arrow are in that subgraph.
pub fn bands(graph: &Graph, layered: &Layered) -> Vec<usize> {
    let band_of_node = |n: usize| graph.subgraph_of(n).map_or(0, |s| s + 1);
    (0..layered.slots.len())
        .map(|slot| match layered.slots[slot] {
            Slot::Node(n) => band_of_node(n),
            Slot::Pass => {
                let edge = layered
                    .segments
                    .iter()
                    .find(|s| s.lower == slot)
                    .map(|s| &graph.edges()[s.edge]);
                match edge.map(|e| (band_of_node(e.from()), band_of_node(e.to()))) {
                    Some((a, b)) if a == b => a,
                    _ => 0,
                }
            }
        })
        .collect()
}

/// The graph in rows, ordered, every row sorted by band; and the bands.
pub fn arrange(graph: &Graph) -> (Layered, Vec<usize>) {
    let mut layered = Layered::build(graph, &layer(graph));
    order(&mut layered);
    let bands = bands(graph, &layered);
    group_rows(&mut layered, &bands);
    (layered, bands)
}

/// Order every row by band, keeping the order within a band.
pub fn group_rows(layered: &mut Layered, bands: &[usize]) {
    for row in &mut layered.rows {
        row.sort_by_key(|s| bands[*s]);
    }
}

/// First and last row holding a slot of band `band`.
pub fn row_span(layered: &Layered, bands: &[usize], band: usize) -> Option<(usize, usize)> {
    let rows: Vec<usize> = (0..layered.rows.len())
        .filter(|&r| layered.rows[r].iter().any(|s| bands[*s] == band))
        .collect();
    Some((*rows.first()?, *rows.last()?))
}
