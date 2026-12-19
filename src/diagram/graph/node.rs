//! A node of a graph diagram.

/// The outline of a node's box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shape {
    #[default]
    Rect,
    /// Rounded corners (`(text)`, `([text])`, `((text))`).
    Round,
    /// A decision (`{text}`).
    Decision,
}

impl Shape {
    /// Corners: top left, top right, bottom left, bottom right.
    pub fn corners(self) -> [char; 4] {
        match self {
            Self::Rect => ['┌', '┐', '└', '┘'],
            Self::Round => ['╭', '╮', '╰', '╯'],
            Self::Decision => ['╱', '╲', '╲', '╱'],
        }
    }
}

/// `id` is how edges name the node, `label` what its box shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    id: String,
    label: String,
    shape: Shape,
    /// Compartments of lines under the label (fields, methods).
    body: Vec<Vec<String>>,
}

impl Node {
    pub fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            shape: Shape::Rect,
            body: Vec::new(),
        }
    }

    pub fn body(&self) -> &[Vec<String>] {
        &self.body
    }

    /// Add `line` to compartment `at` (made when missing).
    pub(crate) fn add_line(&mut self, at: usize, line: &str) {
        while self.body.len() <= at {
            self.body.push(Vec::new());
        }
        self.body[at].push(line.to_string());
    }

    pub fn shape(&self) -> Shape {
        self.shape
    }

    pub(crate) fn set_shape(&mut self, shape: Shape) {
        self.shape = shape;
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub(crate) fn set_label(&mut self, label: &str) {
        self.label = label.to_string();
    }
}
