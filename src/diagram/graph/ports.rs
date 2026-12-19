//! Where arrows leave a box. Arrows with the same mark at the box share a
//! point (an inheritance tree under one triangle); different marks get
//! points of their own, spread along the box border.

use std::collections::BTreeMap;

use super::layered::Layered;
use super::mark::Mark;
use super::model::Graph;
use super::placed::Placed;

/// The marks of the arrows that leave `slot` downwards (not going up), in
/// the order of their first arrow. Fewer than two: they all leave from the centre.
pub fn marks_at(graph: &Graph, layered: &Layered, slot: usize) -> Vec<Mark> {
    let mut marks = Vec::new();
    for seg in layered.segments.iter().filter(|s| s.upper == slot && !s.reversed) {
        let mark = seg.upper_end.map_or(Mark::None, |e| graph.edges()[seg.edge].mark(e));
        if !marks.contains(&mark) {
            marks.push(mark);
        }
    }
    marks
}

/// Cells a box needs across so `ports` points fit `step` apart inside it,
/// `margin` from each corner.
pub fn room_for(ports: usize, step: usize, margin: usize) -> usize {
    if ports < 2 {
        0
    } else {
        2 * margin + (ports - 1) * step + 1
    }
}

/// The point (across) of every mark of `slot`, given the order the marks'
/// arrows go to: by the mean position of what each mark's arrows reach.
pub fn port_points(placed: &Placed, slot: usize, reach: &BTreeMap<Mark, Vec<usize>>) -> BTreeMap<Mark, usize> {
    let mut order: Vec<(f64, Mark)> = reach
        .iter()
        .map(|(m, xs)| (xs.iter().sum::<usize>() as f64 / xs.len().max(1) as f64, *m))
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let k = order.len();
    if k < 2 {
        return order.into_iter().map(|(_, m)| (m, placed.center(slot))).collect();
    }
    let (lo, hi) = placed.extent(slot);
    let (left, right) = (lo + placed.margin, hi - placed.margin);
    let step = (right - left) / (k - 1);
    let mut points = BTreeMap::new();
    for (i, (_, m)) in order.into_iter().enumerate() {
        let mut at = left + i * step;
        while placed.avoided(slot, at) && at < right {
            at += 1;
        }
        points.insert(m, at);
    }
    points
}
