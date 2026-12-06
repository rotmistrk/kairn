//! What a `Shown` status bar item stands for.

/// A bound command, or a prefix that opens a menu of several.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShownKind {
    Command,
    Prefix,
}

impl ShownKind {
    /// The label of an item nobody gave one: `~%k~:%c`, or `~%k~…`.
    pub fn default_label(self) -> &'static str {
        match self {
            Self::Command => "~%k~:%c",
            Self::Prefix => "~%k~…",
        }
    }

    /// The keys-only form (`statusbar verbosity abbr`): `~%k~`, a prefix
    /// `~%k~…` (it still says a menu opens).
    pub fn abbr_label(self) -> &'static str {
        match self {
            Self::Command => "~%k~",
            Self::Prefix => "~%k~…",
        }
    }
}
