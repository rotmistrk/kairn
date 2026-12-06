//! `StatusLine` — the key labels the status bar shows now.

use super::status_item::StatusItem;
use super::verbosity::Verbosity;

/// The labels of the bar, or of an opened menu (a key sequence is half
/// typed): a narrow bar shortens and hides low priorities, a menu pages
/// instead (always with the long labels).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusLine {
    /// "win:" before the items of an opened, listed prefix.
    header: Option<String>,
    items: Vec<StatusItem>,
    menu: bool,
    verbosity: Verbosity,
}

impl StatusLine {
    /// The labels shown while no sequence is typed.
    pub fn bar(items: Vec<StatusItem>, verbosity: Verbosity) -> Self {
        Self {
            header: None,
            items,
            menu: false,
            verbosity,
        }
    }

    /// The continuations of a half-typed sequence.
    pub fn menu(header: Option<String>, items: Vec<StatusItem>) -> Self {
        Self {
            header,
            items,
            menu: true,
            verbosity: Verbosity::default(),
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

    /// How the bar's labels may shorten (`statusbar verbosity`).
    pub fn verbosity(&self) -> Verbosity {
        self.verbosity
    }
}
