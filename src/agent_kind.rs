//! The coding agents kairn runs in terminal tabs.

use txv_widgets::TabLabel;

use crate::kiro_registry::{KiroTabRegistry, CLAUDE_KIND, KIRO_KIND};

/// Which agent a tab runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentKind {
    Kiro,
    Claude,
}

impl AgentKind {
    /// Name for messages ("Kiro", "Claude").
    pub fn product(self) -> &'static str {
        match self {
            Self::Kiro => "Kiro",
            Self::Claude => "Claude",
        }
    }

    /// Source label in the message ring.
    pub fn source(self) -> &'static str {
        match self {
            Self::Kiro => "kiro",
            Self::Claude => "claude",
        }
    }

    /// The agent a tab label belongs to, `None` for other tabs.
    pub fn of_label(label: &TabLabel) -> Option<Self> {
        if label.is_kind(KIRO_KIND) {
            Some(Self::Kiro)
        } else if label.is_kind(CLAUDE_KIND) {
            Some(Self::Claude)
        } else {
            None
        }
    }

    /// The kind of this agent's tab labels.
    pub fn kind(self) -> &'static str {
        match self {
            Self::Kiro => KIRO_KIND,
            Self::Claude => CLAUDE_KIND,
        }
    }

    /// A registry of this agent's tabs.
    pub fn new_registry(self) -> KiroTabRegistry {
        KiroTabRegistry::with_kind(self.kind())
    }
}

#[cfg(test)]
#[path = "agent_kind_tests.rs"]
mod tests;
