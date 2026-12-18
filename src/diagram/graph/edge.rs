//! An arrow between two nodes.

/// From node `from` to node `to` (indexes), with an optional label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    from: usize,
    to: usize,
    label: String,
}

impl Edge {
    pub fn new(from: usize, to: usize, label: &str) -> Self {
        Self {
            from,
            to,
            label: label.to_string(),
        }
    }

    pub fn from(&self) -> usize {
        self.from
    }

    pub fn to(&self) -> usize {
        self.to
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}
