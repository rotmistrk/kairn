//! TermSettings — how a new terminal tab is set up.

use std::sync::Arc;

use txv_widgets::{PageKeys, PtyTerminal};

use crate::keymap::{BoundScrollKeys, SharedBindings};
use crate::settings::AppSettings;

/// The settings every new terminal tab (shell, kiro) starts with.
#[derive(Clone, Debug)]
pub struct TermSettings {
    scrollback: u16,
    cursor_area: u16,
    page_keys: PageKeys,
    alt_screen: bool,
    /// Scroll-mode keys: the live `terminal` bindings.
    scroll_keys: BoundScrollKeys,
}

/// Equal when the tabs start the same (the bindings are the app's).
impl PartialEq for TermSettings {
    fn eq(&self, other: &Self) -> bool {
        (self.scrollback, self.cursor_area, self.page_keys, self.alt_screen)
            == (other.scrollback, other.cursor_area, other.page_keys, other.alt_screen)
    }
}

impl TermSettings {
    /// A shell tab.
    pub fn shell(settings: &AppSettings, bindings: &SharedBindings) -> Self {
        Self::with_alt_screen(settings, settings.alt_screen().shell(), bindings)
    }

    /// A kiro tab.
    pub fn kiro(settings: &AppSettings, bindings: &SharedBindings) -> Self {
        Self::with_alt_screen(settings, settings.alt_screen().kiro(), bindings)
    }

    /// A tab that runs a command (M-x run).
    pub fn run(settings: &AppSettings, bindings: &SharedBindings) -> Self {
        Self::with_alt_screen(settings, settings.alt_screen().run(), bindings)
    }

    fn with_alt_screen(settings: &AppSettings, alt_screen: bool, bindings: &SharedBindings) -> Self {
        Self {
            scrollback: settings.scrollback_lines(),
            cursor_area: settings.cursor_area_lines(),
            page_keys: settings.terminal_page_keys(),
            alt_screen,
            scroll_keys: BoundScrollKeys::new(bindings.clone()),
        }
    }

    /// Lines of history a terminal keeps.
    pub fn scrollback(&self) -> usize {
        usize::from(self.scrollback)
    }

    /// Apply what can be set after the terminal started.
    pub fn apply(&self, term: &mut PtyTerminal) {
        term.set_cursor_area_lines(self.cursor_area);
        term.set_page_keys(self.page_keys);
        term.set_alt_screen_enabled(self.alt_screen);
        term.set_scroll_keys(Arc::new(self.scroll_keys.clone()));
    }
}
