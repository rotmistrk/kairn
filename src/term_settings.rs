//! TermSettings — how a new terminal tab is set up.

use txv_widgets::{PageKeys, PtyTerminal};

use crate::settings::AppSettings;

/// The settings every new terminal tab (shell, kiro) starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TermSettings {
    scrollback: u16,
    cursor_area: u16,
    page_keys: PageKeys,
    alt_screen: bool,
}

impl TermSettings {
    /// A shell tab.
    pub fn shell(settings: &AppSettings) -> Self {
        Self::with_alt_screen(settings, settings.alt_screen().shell())
    }

    /// A kiro tab.
    pub fn kiro(settings: &AppSettings) -> Self {
        Self::with_alt_screen(settings, settings.alt_screen().kiro())
    }

    /// A tab that runs a command (M-x run).
    pub fn run(settings: &AppSettings) -> Self {
        Self::with_alt_screen(settings, settings.alt_screen().run())
    }

    fn with_alt_screen(settings: &AppSettings, alt_screen: bool) -> Self {
        Self {
            scrollback: settings.scrollback_lines(),
            cursor_area: settings.cursor_area_lines(),
            page_keys: settings.terminal_page_keys(),
            alt_screen,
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
    }
}
