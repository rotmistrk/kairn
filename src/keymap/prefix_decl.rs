//! A declared key prefix (`keymap prefix`): its id, labels and priority.

use txv_core::keymap::KeySeq;

use super::labels::Labels;

/// The default priority of a prefix nobody declared (shown last).
pub const AUTO_PREFIX_PRIORITY: i32 = 1;

/// `keymap prefix <class> <keys> -id <id> -label <text> -short <text>
/// -priority <n>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrefixDecl {
    seq: KeySeq,
    id: Option<String>,
    labels: Labels,
    priority: i32,
}

impl PrefixDecl {
    pub fn new(seq: KeySeq) -> Self {
        Self {
            seq,
            id: None,
            labels: Labels::default(),
            priority: AUTO_PREFIX_PRIORITY,
        }
    }

    pub fn with_id(self, id: Option<String>) -> Self {
        Self { id, ..self }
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

    pub fn with_priority(self, priority: i32) -> Self {
        Self { priority, ..self }
    }

    /// The same declaration for other keys (its prefix was moved).
    pub fn with_seq(self, seq: KeySeq) -> Self {
        Self { seq, ..self }
    }

    pub fn seq(&self) -> &KeySeq {
        &self.seq
    }

    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// The long label, or the default `~%k~…`.
    pub fn label(&self) -> &str {
        self.labels.long().unwrap_or("~%k~…")
    }

    /// The labels as given (`-label`, `-short`).
    pub fn labels(&self) -> &Labels {
        &self.labels
    }

    pub fn priority(&self) -> i32 {
        self.priority
    }
}
