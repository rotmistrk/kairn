//! Typing into the focused view, one key at a time, as a user does.
#![allow(dead_code)]

use txv_core::event::{KeyCode, KeyMod};

use crate::helpers::TestHarness;

pub fn key(h: &mut TestHarness, code: KeyCode, mods: KeyMod) {
    h.inject_key(code, mods);
    h.run_cycles(2);
}

/// Each character of `text` as its own key press.
pub fn keys(h: &mut TestHarness, text: &str) {
    for ch in text.chars() {
        key(h, KeyCode::Char(ch), KeyMod::default());
    }
}

pub fn escape(h: &mut TestHarness) {
    key(h, KeyCode::Esc, KeyMod::default());
}

/// `:cmd` + Enter in the focused editor.
pub fn colon(h: &mut TestHarness, cmd: &str) {
    key(h, KeyCode::Char(':'), KeyMod::default());
    h.inject_str(cmd);
    key(h, KeyCode::Enter, KeyMod::default());
    h.run_cycles(2);
}

/// Go to 1-based line `n` (vi `nG`).
pub fn goto_line(h: &mut TestHarness, n: usize) {
    keys(h, &format!("{n}G"));
}
