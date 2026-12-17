//! The coding agents kairn runs in terminal tabs.

use crate::kiro_registry::{KiroTabRegistry, CLAUDE_PREFIX, TITLE_PREFIX};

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

    /// The agent a tab title belongs to, `None` for other tabs.
    pub fn of_title(title: &str) -> Option<Self> {
        if title.starts_with(TITLE_PREFIX) {
            Some(Self::Kiro)
        } else if title.starts_with(CLAUDE_PREFIX) {
            Some(Self::Claude)
        } else {
            None
        }
    }

    /// A registry of this agent's tabs.
    pub fn new_registry(self) -> KiroTabRegistry {
        KiroTabRegistry::with_prefix(match self {
            Self::Kiro => TITLE_PREFIX,
            Self::Claude => CLAUDE_PREFIX,
        })
    }
}

#[cfg(test)]
#[path = "agent_kind_tests.rs"]
mod tests;
