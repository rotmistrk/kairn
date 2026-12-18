//! Token spans of diagram text, for syntax highlighting and completion.

/// What a piece of diagram text is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenRole {
    Keyword,
    /// A participant, node or entity name.
    Name,
    /// An arrow or connector.
    Arrow,
    /// Free text: a message, a note, a label.
    Label,
    Comment,
}

/// Characters `start..end` of `line` (0-based, in the block's text) have `role`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    line: usize,
    start: usize,
    end: usize,
    role: TokenRole,
}

impl Span {
    pub fn new(line: usize, range: (usize, usize), role: TokenRole) -> Self {
        Self {
            line,
            start: range.0,
            end: range.1,
            role,
        }
    }

    pub fn line(&self) -> usize {
        self.line
    }
    pub fn start(&self) -> usize {
        self.start
    }
    pub fn end(&self) -> usize {
        self.end
    }
    pub fn role(&self) -> TokenRole {
        self.role
    }
}
