//! One key label of the status bar, written out.

/// A label ("~F1~:Help", `~` marks the highlight) and its priority: when
/// the bar is narrow, lower priorities hide first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusItem {
    text: String,
    priority: i32,
}

impl StatusItem {
    pub fn new(text: String, priority: i32) -> Self {
        Self { text, priority }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn priority(&self) -> i32 {
        self.priority
    }
}
