//! A pattern with one change.

use super::change::Change;
use super::pattern::Pattern;

/// "For roots matching `pattern`, apply `change`."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pattern: Pattern,
    change: Change,
}

impl Rule {
    pub fn new(pattern: Pattern, change: Change) -> Rule {
        Rule { pattern, change }
    }

    pub fn pattern(&self) -> &Pattern {
        &self.pattern
    }

    pub fn change(&self) -> &Change {
        &self.change
    }
}
