//! `Labels` — the status bar labels given for a binding, a prefix or a
//! `statusbar show` entry: the long one (`-label`) and the short one
//! (`-short`, the compact form). Either may be missing.

/// A long and a short label template (`~%k~:Help`, `~%k~:H`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Labels {
    long: Option<String>,
    short: Option<String>,
}

impl Labels {
    pub fn new(long: Option<&str>, short: Option<&str>) -> Self {
        Self {
            long: long.map(str::to_string),
            short: short.map(str::to_string),
        }
    }

    /// The long label (`-label`).
    pub fn long(&self) -> Option<&str> {
        self.long.as_deref()
    }

    /// The short label (`-short`).
    pub fn short(&self) -> Option<&str> {
        self.short.as_deref()
    }

    pub fn is_empty(&self) -> bool {
        self.long.is_none() && self.short.is_none()
    }

    pub fn with_long(self, long: Option<String>) -> Self {
        Self { long, ..self }
    }

    pub fn with_short(self, short: Option<String>) -> Self {
        Self { short, ..self }
    }

    /// These labels, each missing one taken from `fallback`.
    pub fn or(self, fallback: &Labels) -> Self {
        Self {
            long: self.long.or_else(|| fallback.long.clone()),
            short: self.short.or_else(|| fallback.short.clone()),
        }
    }
}
