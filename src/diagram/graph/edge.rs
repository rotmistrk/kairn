//! An arrow between two nodes.

use super::end::End;
use super::mark::Mark;

/// How an arrow's line looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord)]
pub enum LineStyle {
    Dotted,
    #[default]
    Solid,
    Thick,
}

/// From node `from` to node `to` (indexes). `label` is shown at the `to`
/// end; each end has a mark and a short text (a cardinality).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    from: usize,
    to: usize,
    label: String,
    style: LineStyle,
    marks: (Mark, Mark),
    texts: (String, String),
}

impl Edge {
    /// A solid arrow with a head at `to`.
    pub fn new(from: usize, to: usize, label: &str) -> Self {
        Self {
            from,
            to,
            label: label.to_string(),
            style: LineStyle::Solid,
            marks: (Mark::None, Mark::Arrow),
            texts: (String::new(), String::new()),
        }
    }

    /// The same arrow drawn with `style`, with or without a head at `to`.
    pub fn styled(self, style: LineStyle, head: bool) -> Self {
        let to = if head {
            Mark::Arrow
        } else {
            Mark::None
        };
        Self {
            style,
            marks: (self.marks.0, to),
            ..self
        }
    }

    /// The same arrow with marks `(at from, at to)`.
    pub fn with_marks(self, marks: (Mark, Mark)) -> Self {
        Self { marks, ..self }
    }

    /// The same arrow with texts `(at from, at to)`.
    pub fn with_texts(self, from: &str, to: &str) -> Self {
        Self {
            texts: (from.to_string(), to.to_string()),
            ..self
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

    pub fn style(&self) -> LineStyle {
        self.style
    }

    /// True when the arrow has a mark at its `to` end.
    pub fn has_head(&self) -> bool {
        self.marks.1 != Mark::None
    }

    /// The mark at `end`.
    pub fn mark(&self, end: End) -> Mark {
        match end {
            End::From => self.marks.0,
            End::To => self.marks.1,
        }
    }

    /// The text of `end` alone (a cardinality), without the label.
    pub fn own_text(&self, end: End) -> &str {
        match end {
            End::From => &self.texts.0,
            End::To => &self.texts.1,
        }
    }

    /// What is written at `end`: its text, and at `to` also the label.
    pub fn text(&self, end: End) -> String {
        let (own, label) = match end {
            End::From => (self.texts.0.as_str(), ""),
            End::To => (self.texts.1.as_str(), self.label.as_str()),
        };
        [own, label]
            .iter()
            .filter(|t| !t.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ")
    }
}
