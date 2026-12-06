//! `KeysView` — the key labels of the status bar ("F1:Help  C-w…"), and
//! while a key sequence is half typed, its continuations.
//!
//! What it shows comes from `statusbar show` (the layout), the bindings
//! (`keymap`) and the dispatcher's state, read on every event, so a
//! change in any of them shows at once.

use std::time::Instant;

use txv_core::prelude::*;

use super::keys_fit::{fit, full_text};
use super::markup::{markup, plain_width};
use crate::keymap::{compose, SharedBindings, StatusLine};

/// The widest an opened menu asks for (the rest is on the next pages).
const MAX_MENU_WIDTH: usize = 72;

/// The status bar item of the key labels.
pub struct KeysView {
    state: ViewState,
    bindings: SharedBindings,
    line: StatusLine,
    page: usize,
    /// When the menu page last turned (`statusbar paging -every`).
    turned: Instant,
}

impl KeysView {
    pub fn new(bindings: SharedBindings) -> Self {
        let mut state = ViewState::new(ViewOptions::default().with_preprocess());
        state.set_bounds(Rect::new(0, 0, 0, 1));
        Self {
            state,
            bindings,
            line: StatusLine::default(),
            page: 0,
            turned: Instant::now(),
        }
    }

    /// Re-read what to show; ask for its full width again (the bar may
    /// have given less last time).
    fn refresh(&mut self) {
        let layout = self.bindings.layout(Clone::clone).unwrap_or_default();
        let ctx = self.bindings.context(Clone::clone).unwrap_or_default();
        let line = self
            .bindings
            .read(|reg| compose(reg, &layout, &ctx))
            .unwrap_or_default();
        if line != self.line || ctx.page() != self.page {
            self.line = line;
            self.page = ctx.page();
            self.state.mark_dirty();
        }
        let width = u16::try_from(self.natural_width()).unwrap_or(u16::MAX);
        let b = self.state.bounds();
        if b.w() != width {
            self.state.set_bounds(Rect::new(b.x(), b.y(), width, 1));
        }
    }

    /// Everything plus a column each side; a menu asks for less.
    fn natural_width(&self) -> usize {
        match full_text(&self.line) {
            text if text.is_empty() => 0,
            text if self.line.is_menu() => plain_width(&text).min(MAX_MENU_WIDTH) + 2,
            text => plain_width(&text) + 2,
        }
    }

    /// `statusbar paging -every`: turn the menu page when it is time.
    fn pan(&mut self) {
        let every = self.bindings.layout(|l| l.paging_every()).flatten();
        let (Some(every), true) = (every, self.line.is_menu()) else {
            self.turned = Instant::now();
            return;
        };
        if self.turned.elapsed() >= every {
            self.bindings.context_mut(|c| c.next_page());
            self.turned = Instant::now();
        }
    }

    /// The labels that fit, as they are drawn.
    pub fn text(&self) -> String {
        let width = usize::from(self.state.bounds().w()).saturating_sub(2);
        fit(&self.line, width, self.page)
    }
}

impl View for KeysView {
    delegate_view_state!(state);

    fn draw(&mut self) {
        let style = palette().style(StyleId::StatusBar);
        let bold = style.with_attrs(style.attrs().bold());
        let text = self.text();
        let width = self.state.bounds().w().saturating_sub(1);
        let buf = self.state.buffer_mut();
        buf.fill(' ', style);
        let mut x: u16 = 1;
        for (ch, highlight) in markup(&text) {
            let cw = display_char_width(ch);
            if x + cw > width {
                break;
            }
            buf.put(
                x,
                0,
                ch,
                if highlight {
                    bold
                } else {
                    style
                },
            );
            x += cw;
        }
    }

    /// Re-read on every event: a `keymap` or `statusbar` change, a focus
    /// change or a typed key shows at once.
    fn handle(&mut self, event: &Event) -> HandleResult {
        if let Event::Tick = event {
            self.pan();
        }
        self.refresh();
        HandleResult::Ignored
    }
}
