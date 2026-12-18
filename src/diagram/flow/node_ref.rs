//! A node as a statement names it: `A`, `A[Text]`, `B{Ok?}`.

use crate::diagram::graph::node::Shape;

/// The id, and the label and shape when the statement gives them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeRef {
    pub(crate) id: String,
    pub(crate) label: Option<(String, Shape)>,
    /// Columns of the id.
    pub(crate) id_cols: (usize, usize),
    /// Columns of the label text, when there is one.
    pub(crate) label_cols: Option<(usize, usize)>,
}
