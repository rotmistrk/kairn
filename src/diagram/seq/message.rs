//! A message between two lanes.

/// Solid or dotted line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Solid,
    Dotted,
}

/// What the end of the line looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Head {
    /// `->>`: a filled arrow.
    Arrow,
    /// `->`: a plain line.
    None,
    /// `-x`: a cross.
    Cross,
    /// `-)`: an open arrow (asynchronous).
    Open,
}

/// `from -> to: text`, lanes by index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    from: usize,
    to: usize,
    line: LineKind,
    head: Head,
    text: String,
}

impl Message {
    pub fn new(ends: (usize, usize), arrow: (LineKind, Head), text: &str) -> Self {
        Self {
            from: ends.0,
            to: ends.1,
            line: arrow.0,
            head: arrow.1,
            text: text.to_string(),
        }
    }

    pub fn from(&self) -> usize {
        self.from
    }
    pub fn to(&self) -> usize {
        self.to
    }
    pub fn line(&self) -> LineKind {
        self.line
    }
    pub fn head(&self) -> Head {
        self.head
    }
    pub fn text(&self) -> &str {
        &self.text
    }
}
