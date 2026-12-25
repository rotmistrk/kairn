//! One change a rule makes to a setting.

use std::time::Duration;

/// How a rule edits a list setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListOp {
    /// Replace the list.
    Set(Vec<String>),
    /// Add entries.
    Add(Vec<String>),
    /// Remove entries (built-in ones too).
    Del(Vec<String>),
}

/// A setting and the new value or edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Ignore(ListOp),
    Hide(ListOp),
    ReposDepth(u32),
    /// `None` is `off`.
    Poll(Option<Duration>),
    /// `None` is unlimited.
    TreeDepth(Option<u32>),
    /// Time and entries one scan may use.
    Budget(Duration, usize),
    Warn(bool),
}

impl Change {
    /// The option name used on the command line (`-ignore`).
    pub fn option(&self) -> &'static str {
        match self {
            Change::Ignore(_) => "ignore",
            Change::Hide(_) => "hide",
            Change::ReposDepth(_) => "repos-depth",
            Change::Poll(_) => "poll",
            Change::TreeDepth(_) => "tree-depth",
            Change::Budget(..) => "budget",
            Change::Warn(_) => "warn",
        }
    }
}
