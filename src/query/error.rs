//! QueryError — a problem in a `:select` query, with where it is.

use std::fmt;

/// A query that cannot be parsed or run. `pos` is a 0-based character
/// offset into the query text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryError {
    pos: usize,
    message: String,
}

/// Result of parsing or running a query.
pub type QResult<T> = Result<T, QueryError>;

impl QueryError {
    pub fn new(pos: usize, message: impl Into<String>) -> Self {
        Self {
            pos,
            message: message.into(),
        }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (at column {})", self.message, self.pos + 1)
    }
}

impl std::error::Error for QueryError {}
