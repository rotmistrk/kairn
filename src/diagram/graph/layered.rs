//! A graph in rows: every node in a slot of its row, long arrows through a
//! pass slot in each row they cross, so every piece joins neighbouring rows.

use super::end::End;
use super::layering::Layering;
use super::model::Graph;
use super::segment::Segment;
use super::slot::Slot;

/// Rows of slot ids, the slots, and the arrow pieces between rows.
#[derive(Debug, Clone)]
pub struct Layered {
    pub(crate) rows: Vec<Vec<usize>>,
    pub(crate) slots: Vec<Slot>,
    pub(crate) segments: Vec<Segment>,
}

impl Layered {
    /// Build from `graph` and its `layering`. An arrow that closes a cycle
    /// is drawn going up; arrows within one row and self loops are left out.
    pub fn build(graph: &Graph, layering: &Layering) -> Self {
        let mut me = Self {
            rows: vec![Vec::new(); layering.count()],
            slots: Vec::new(),
            segments: Vec::new(),
        };
        let node_slot: Vec<usize> = (0..graph.nodes().len())
            .map(|n| me.add_slot(layering.layer_of(n), Slot::Node(n)))
            .collect();
        for (i, e) in graph.edges().iter().enumerate() {
            let (lf, lt) = (layering.layer_of(e.from()), layering.layer_of(e.to()));
            let ends = (node_slot[e.from()], node_slot[e.to()]);
            if lf < lt {
                me.chain(i, (ends.0, ends.1), (lf, lt), false);
            } else if lt < lf {
                me.chain(i, (ends.1, ends.0), (lt, lf), true);
            }
        }
        me
    }

    /// Pieces of arrow `edge` from slot `top` (row `rows.0`) down to slot
    /// `bottom` (row `rows.1`). `up`: the arrow goes up (its `to` is on top).
    fn chain(&mut self, edge: usize, ends: (usize, usize), rows: (usize, usize), up: bool) {
        let (top_end, bottom_end) = if up {
            (End::To, End::From)
        } else {
            (End::From, End::To)
        };
        let mut upper = ends.0;
        for row in rows.0 + 1..=rows.1 {
            let last = row == rows.1;
            let lower = if last {
                ends.1
            } else {
                self.add_slot(row, Slot::Pass)
            };
            self.segments.push(Segment {
                upper,
                lower,
                edge,
                upper_end: (row == rows.0 + 1).then_some(top_end),
                lower_end: last.then_some(bottom_end),
                reversed: up,
            });
            upper = lower;
        }
    }

    fn add_slot(&mut self, row: usize, slot: Slot) -> usize {
        self.slots.push(slot);
        let id = self.slots.len() - 1;
        self.rows[row].push(id);
        id
    }

    /// The row a slot is in.
    pub fn row_of(&self, slot: usize) -> usize {
        self.rows.iter().position(|r| r.contains(&slot)).unwrap_or(0)
    }
}
