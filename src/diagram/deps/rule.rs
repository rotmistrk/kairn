//! One rule being read: its line, targets and prerequisites.

/// `targets: prereqs ; command` at `line`.
#[derive(Debug, Clone, Default)]
pub struct Rule {
    pub(crate) line: usize,
    pub(crate) targets: Vec<usize>,
    pub(crate) prereqs: Vec<usize>,
    pub(crate) command: Option<String>,
}
