//! `BoundLabel` — a status bar label ("F1:Help") whose key is read from the
//! live bindings, so a rebinding shows at once and an unbound action hides.

use txv_core::keymap::format_key;
use txv_core::prelude::*;

use crate::keymap::SharedBindings;

/// Shows "<key>:<label>" for the first key of what `action` is bound to.
pub struct BoundLabel {
    state: ViewState,
    bindings: SharedBindings,
    class: &'static str,
    action: &'static str,
    label: &'static str,
    key: String,
}

impl BoundLabel {
    /// `(action, label)` of `class`, e.g. `("help", "Help")`.
    pub fn new(bindings: SharedBindings, class: &'static str, action_label: (&'static str, &'static str)) -> Self {
        let (action, label) = action_label;
        let mut view = Self {
            state: ViewState::new(ViewOptions::default().with_preprocess()),
            bindings,
            class,
            action,
            label,
            key: String::new(),
        };
        view.refresh();
        view
    }

    /// Re-read the key; resize when it changed.
    fn refresh(&mut self) {
        let (class, action) = (self.class, self.action);
        let key = self
            .bindings
            .read(|reg| {
                let seq = reg.class(class).ok()?.key_for(action)?.clone();
                seq.keys().first().map(format_key)
            })
            .flatten();
        let key = key.unwrap_or_default();
        if key == self.key {
            return;
        }
        self.key = key;
        let text = self.text();
        let width = if text.is_empty() {
            0
        } else {
            display_width(&text, 1) + 2
        };
        let b = self.state.bounds();
        self.state.set_bounds(Rect::new(b.x(), b.y(), width, 1));
        self.state.mark_dirty();
    }

    /// "F1:Help", or "" when the action is not bound.
    pub fn text(&self) -> String {
        if self.key.is_empty() {
            return String::new();
        }
        format!("{}:{}", self.key, self.label)
    }
}

impl View for BoundLabel {
    delegate_view_state!(state);

    fn draw(&mut self) {
        let style = palette().style(StyleId::StatusBar);
        let bold = style.with_attrs(style.attrs().bold());
        let (key, rest) = (self.key.clone(), format!(":{}", self.label));
        let buf = self.state.buffer_mut();
        buf.fill(' ', style);
        if key.is_empty() {
            return;
        }
        buf.print(1, 0, &key, bold);
        buf.print(1 + display_width(&key, 1), 0, &rest, style);
    }

    /// Re-read on every event: a `keymap` change shows on the next tick.
    fn handle(&mut self, _event: &Event) -> HandleResult {
        self.refresh();
        HandleResult::Ignored
    }
}
