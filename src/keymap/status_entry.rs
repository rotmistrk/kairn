//! One `statusbar show` entry: a command (or prefix id) the status bar shows.

use super::labels::Labels;

/// The default priority of a shown command.
pub const DEFAULT_ENTRY_PRIORITY: i32 = 5;

/// `statusbar show <command|prefix-id> -priority N -label TEXT -short TEXT
/// -solo`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusEntry {
    name: String,
    /// None: the default (a prefix's own priority, else
    /// `DEFAULT_ENTRY_PRIORITY`).
    priority: Option<i32>,
    labels: Labels,
    solo: bool,
}

impl StatusEntry {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            priority: None,
            labels: Labels::default(),
            solo: false,
        }
    }

    pub fn with_priority(self, priority: i32) -> Self {
        Self {
            priority: Some(priority),
            ..self
        }
    }

    pub fn with_label(self, label: Option<String>) -> Self {
        Self {
            labels: self.labels.with_long(label),
            ..self
        }
    }

    pub fn with_short(self, short: Option<String>) -> Self {
        Self {
            labels: self.labels.with_short(short),
            ..self
        }
    }

    /// Keep it on its own: not folded into its prefix.
    pub fn solo(self) -> Self {
        Self { solo: true, ..self }
    }

    /// The command name (`*` matches any text) or prefix id.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The priority given with `-priority`, if any.
    pub fn priority(&self) -> Option<i32> {
        self.priority
    }

    /// The long label (`-label`).
    pub fn label(&self) -> Option<&str> {
        self.labels.long()
    }

    /// The labels given (`-label`, `-short`).
    pub fn labels(&self) -> &Labels {
        &self.labels
    }

    pub fn is_solo(&self) -> bool {
        self.solo
    }

    /// True when `command` is this entry's command (glob `*`).
    pub fn matches(&self, command: &str) -> bool {
        glob_match(&self.name, command)
    }
}

/// `*` matches any run of characters; everything else matches itself.
fn glob_match(pattern: &str, text: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == text,
        Some((head, tail)) => {
            let Some(rest) = text.strip_prefix(head) else {
                return false;
            };
            (0..=rest.len())
                .filter(|i| rest.is_char_boundary(*i))
                .any(|i| glob_match(tail, &rest[i..]))
        }
    }
}
