//! A named group of nodes, drawn as a frame around them.

/// The title and the member nodes (indexes), in the order they joined.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subgraph {
    title: String,
    members: Vec<usize>,
}

impl Subgraph {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            members: Vec::new(),
        }
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn members(&self) -> &[usize] {
        &self.members
    }

    pub(crate) fn add(&mut self, node: usize) {
        if !self.members.contains(&node) {
            self.members.push(node);
        }
    }
}
