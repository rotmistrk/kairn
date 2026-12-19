//! A graph diagram: nodes and arrows, in the order the text names them.

use super::edge::Edge;
use super::node::{Node, Shape};
use super::subgraph::Subgraph;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    /// Drawn left to right (else top to bottom).
    left_to_right: bool,
    subgraphs: Vec<Subgraph>,
}

impl Graph {
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    pub fn subgraphs(&self) -> &[Subgraph] {
        &self.subgraphs
    }

    /// The subgraph node `node` is in.
    pub fn subgraph_of(&self, node: usize) -> Option<usize> {
        self.subgraphs.iter().position(|s| s.members().contains(&node))
    }

    /// Start a subgraph titled `title`; returns its index.
    pub fn add_subgraph(&mut self, title: &str) -> usize {
        self.subgraphs.push(Subgraph::new(title));
        self.subgraphs.len() - 1
    }

    /// Put `node` in subgraph `at`, unless it is in one already.
    pub fn put_in(&mut self, at: usize, node: usize) {
        if self.subgraph_of(node).is_none() {
            if let Some(s) = self.subgraphs.get_mut(at) {
                s.add(node);
            }
        }
    }

    pub fn left_to_right(&self) -> bool {
        self.left_to_right
    }

    pub fn set_left_to_right(&mut self, on: bool) {
        self.left_to_right = on;
    }

    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.id() == id)
    }

    /// The node with id `id`, added (labelled with the id) when it is new.
    pub fn ensure(&mut self, id: &str) -> usize {
        match self.index_of(id) {
            Some(i) => i,
            None => {
                self.nodes.push(Node::new(id, id));
                self.nodes.len() - 1
            }
        }
    }

    /// Give node `id` a label (added when new).
    pub fn label(&mut self, id: &str, label: &str) -> usize {
        let at = self.ensure(id);
        self.nodes[at].set_label(label);
        at
    }

    /// Add an arrow; the same arrow twice is kept once.
    pub fn connect(&mut self, from: usize, to: usize, label: &str) {
        self.push_edge(Edge::new(from, to, label));
    }

    /// Add `edge`; the same arrow twice is kept once.
    pub fn push_edge(&mut self, edge: Edge) {
        if !self.edges.contains(&edge) {
            self.edges.push(edge);
        }
    }

    /// Add `line` to compartment `part` of node `at`.
    pub fn add_line(&mut self, at: usize, part: usize, line: &str) {
        self.nodes[at].add_line(part, line);
    }

    /// Give node `at` a shape.
    pub fn shape(&mut self, at: usize, shape: Shape) {
        self.nodes[at].set_shape(shape);
    }
}
