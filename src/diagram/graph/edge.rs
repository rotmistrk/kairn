//! An arrow between two nodes.

/// How an arrow's line looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord)]
pub enum LineStyle {
    Dotted,
    #[default]
    Solid,
    Thick,
}

/// From node `from` to node `to` (indexes), with an optional label. `head`:
/// an arrow head at `to` (a plain line without).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    from: usize,
    to: usize,
    label: String,
    style: LineStyle,
    head: bool,
}

impl Edge {
    pub fn new(from: usize, to: usize, label: &str) -> Self {
        Self {
            from,
            to,
            label: label.to_string(),
            style: LineStyle::Solid,
            head: true,
        }
    }

    /// The same arrow drawn with `style`, with or without a head.
    pub fn styled(self, style: LineStyle, head: bool) -> Self {
        Self { style, head, ..self }
    }

    pub fn style(&self) -> LineStyle {
        self.style
    }

    pub fn has_head(&self) -> bool {
        self.head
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
