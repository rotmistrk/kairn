//! A graph in rows: every node in a slot of its row, long arrows through a
//! pass slot in each row they cross, so every piece joins neighbouring rows.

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
    /// Build from `graph` and its `layering`; cut arrows and self loops are left out.
    pub fn build(graph: &Graph, layering: &Layering) -> Self {
        let mut me = Self {
            rows: vec![Vec::new(); layering.count()],
            slots: Vec::new(),
            segments: Vec::new(),
        };
        let mut node_slot = Vec::with_capacity(graph.nodes().len());
        for n in 0..graph.nodes().len() {
            node_slot.push(me.add_slot(layering.layer_of(n), Slot::Node(n)));
        }
        for (i, e) in graph.edges().iter().enumerate() {
            if layering.cut().contains(&i) || e.from() == e.to() {
                continue;
            }
            let (top, bottom) = (layering.layer_of(e.from()), layering.layer_of(e.to()));
            let mut upper = node_slot[e.from()];
            for row in top + 1..bottom {
                let pass = me.add_slot(row, Slot::Pass);
                me.segments.push(Segment {
                    upper,
                    lower: pass,
                    edge: i,
                    last: false,
                });
                upper = pass;
            }
            let lower = node_slot[e.to()];
            me.segments.push(Segment {
                upper,
                lower,
                edge: i,
                last: true,
            });
        }
        me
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
