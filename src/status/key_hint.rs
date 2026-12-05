//! `KeyHintView` — "C-w: ~s~ split-h  ~v~ split-v ..." while a key sequence
//! is in progress, in any binding class.

use txv_core::prelude::*;

use crate::commands::CM_KEY_HINT;

/// Widest hint shown; a longer one ends with "…" (`keymap list` has all).
const MAX_WIDTH: usize = 72;

/// Shows the hint sent with `CM_KEY_HINT`; hidden (no width) otherwise.
pub struct KeyHintView {
    state: ViewState,
    text: String,
}

impl KeyHintView {
    pub fn new() -> Self {
        let mut state = ViewState::new(ViewOptions::default().with_preprocess());
        state.set_bounds(Rect::new(0, 0, 0, 1));
        Self {
            state,
            text: String::new(),
        }
    }

    fn set_text(&mut self, text: Option<String>) {
        self.text = shorten(&text.unwrap_or_default(), MAX_WIDTH);
        let width = if self.text.is_empty() {
            0
        } else {
            display_width(&plain_text(&self.text), 1) + 2
        };
        let b = self.state.bounds();
        self.state.set_bounds(Rect::new(b.x(), b.y(), width, 1));
        self.state.mark_dirty();
    }
}

impl Default for KeyHintView {
    fn default() -> Self {
        Self::new()
    }
}

impl View for KeyHintView {
    delegate_view_state!(state);

    fn draw(&mut self) {
        let style = palette().style(StyleId::StatusBar);
        let bold = style.with_attrs(style.attrs().bold());
        let text = self.text.clone();
        let buf = self.state.buffer_mut();
        buf.fill(' ', style);
        let mut x: u16 = 1;
        for (ch, key) in markup(&text) {
            buf.put(
                x,
                0,
                ch,
                if key {
                    bold
                } else {
                    style
                },
            );
            x += display_char_width(ch);
        }
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        let Event::Command {
            id: CM_KEY_HINT, data, ..
        } = event
        else {
            return HandleResult::Ignored;
        };
        let text = data
            .as_ref()
            .and_then(|d| d.downcast_ref::<Option<String>>())
            .cloned()
            .flatten();
        self.set_text(text);
        HandleResult::Consumed
    }
}

/// `~x~` marks a key (shown bold); `~~` is a literal `~`.
fn markup(text: &str) -> Vec<(char, bool)> {
    let mut out = Vec::new();
    let mut key = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '~' && chars.peek() != Some(&'~') {
            key = !key;
            continue;
        }
        if ch == '~' {
            chars.next();
        }
        out.push((ch, key));
    }
    out
}

fn plain_text(text: &str) -> String {
    markup(text).into_iter().map(|(c, _)| c).collect()
}

/// `text` cut to `max` visible characters (markup kept), ending with "…".
fn shorten(text: &str, max: usize) -> String {
    if plain_text(text).chars().count() <= max {
        return text.to_string();
    }
    let mut out = String::new();
    let mut shown = 0;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '~' && chars.peek() != Some(&'~') {
            out.push(ch);
            continue;
        }
        if shown + 1 >= max {
            break;
        }
        out.push(ch);
        shown += 1;
    }
    if out.matches('~').count() % 2 == 1 {
        out.push('~');
    }
    out.push('…');
    out
}
