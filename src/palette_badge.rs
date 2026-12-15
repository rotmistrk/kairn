//! Badge sub-palette.

use txv_core::cell::Style;

#[derive(Clone, Debug)]
pub struct BadgePalette {
    busy: Style,
    idle: Style,
    exited: Style,
    /// A terminal in scroll mode.
    scroll: Style,
    /// A program reported an error or a failed command.
    error: Style,
    /// A program waits for the user.
    attention: Style,
    /// Finished or notified while not looking.
    unread: Style,
}

impl BadgePalette {
    pub fn new(busy: Style, idle: Style, exited: Style, scroll: Style, signals: [Style; 3]) -> Self {
        let [error, attention, unread] = signals;
        Self {
            busy,
            idle,
            exited,
            scroll,
            error,
            attention,
            unread,
        }
    }

    pub fn busy(&self) -> Style {
        self.busy
    }
    pub fn idle(&self) -> Style {
        self.idle
    }
    pub fn exited(&self) -> Style {
        self.exited
    }
    pub fn scroll(&self) -> Style {
        self.scroll
    }
    pub fn error(&self) -> Style {
        self.error
    }
    pub fn attention(&self) -> Style {
        self.attention
    }
    pub fn unread(&self) -> Style {
        self.unread
    }
}
