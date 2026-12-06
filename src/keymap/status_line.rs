//! `StatusLine` — the key labels the status bar shows now.

use super::status_item::StatusItem;

/// The labels of the bar, or of an opened menu (a key sequence is half
/// typed): a narrow bar hides low priorities, a menu pages instead.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusLine {
    /// "win:" before the items of an opened, listed prefix.
    header: Option<String>,
    items: Vec<StatusItem>,
    menu: bool,
}

impl StatusLine {
    /// The labels shown while no sequence is typed.
    pub fn bar(items: Vec<StatusItem>) -> Self {
        Self {
            header: None,
            items,
            menu: false,
        }
    }

    /// The continuations of a half-typed sequence.
    pub fn menu(header: Option<String>, items: Vec<StatusItem>) -> Self {
        Self {
            header,
            items,
            menu: true,
        }
    }

    pub fn header(&self) -> Option<&str> {
        self.header.as_deref()
    }

    pub fn items(&self) -> &[StatusItem] {
        &self.items
    }

    pub fn is_menu(&self) -> bool {
        self.menu
    }
}
