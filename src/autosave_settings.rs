//! AutosaveSettings — whether and how soon a table or tree tab saves itself.

use std::time::Duration;

/// Autosave of one kind of document view (`csv.autosave`, `json.autosave`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AutosaveSettings {
    enabled: bool,
    delay: Duration,
}

impl AutosaveSettings {
    pub fn new(enabled: bool, delay: Duration) -> Self {
        Self { enabled, delay }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// How long a tab may stay unsaved before it is written.
    pub fn delay(&self) -> Duration {
        self.delay
    }
}
