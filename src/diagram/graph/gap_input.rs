//! What the arrows between two rows are built from.

use super::layered::Layered;
use super::model::Graph;
use super::placed::Placed;

/// The graph, its rows and where the slots are.
pub struct GapInput<'a> {
    pub(crate) graph: &'a Graph,
    pub(crate) layered: &'a Layered,
    pub(crate) placed: &'a Placed,
}
