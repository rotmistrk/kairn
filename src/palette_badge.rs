//! Badge sub-palette.

use txv_core::cell::Style;

#[derive(Clone, Debug)]
pub struct BadgePalette {
    busy: Style,
    idle: Style,
    exited: Style,
    /// A terminal in scroll mode.
    scroll: Style,
}

impl BadgePalette {
    pub fn new(busy: Style, idle: Style, exited: Style, scroll: Style) -> Self {
        Self {
            busy,
            idle,
            exited,
            scroll,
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
}
