//! Which row each node of a graph goes in.

/// The row of every node, and the arrows left out to break cycles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layering {
    layer_of: Vec<usize>,
    cut: Vec<usize>,
}

impl Layering {
    pub fn new(layer_of: Vec<usize>, cut: Vec<usize>) -> Self {
        Self { layer_of, cut }
    }

    /// Row of node `n` (0 is the top).
    pub fn layer_of(&self, n: usize) -> usize {
        self.layer_of[n]
    }

    /// Number of rows.
    pub fn count(&self) -> usize {
        self.layer_of.iter().max().map_or(0, |m| m + 1)
    }

    /// Indexes of the arrows that close a cycle (not used for layering).
    pub fn cut(&self) -> &[usize] {
        &self.cut
    }
}
