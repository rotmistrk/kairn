//! Key binding scenarios: M-x lines, the message ring, the status row.
#![allow(dead_code)]

use txv_core::event::{KeyCode, KeyMod};

use crate::fixtures::keys::key;
use crate::helpers::TestHarness;

/// Type `line` at the M-x prompt (opened with its default key, M-x).
pub fn mx(h: &mut TestHarness, line: &str) {
    key(h, KeyCode::Char('x'), KeyMod::ALT);
    h.inject_str(line);
    key(h, KeyCode::Enter, KeyMod::default());
    h.run_cycles(2);
}

/// Every message in the ring, oldest first.
pub fn ring(h: &TestHarness) -> Vec<String> {
    h.state
        .messages()
        .lock()
        .map(|r| r.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default()
}

/// True when a ring message contains every part.
pub fn ring_has(h: &TestHarness, parts: &[&str]) -> bool {
    ring(h).iter().any(|m| parts.iter().all(|p| m.contains(p)))
}

/// The status bar (last screen row).
pub fn status_row(h: &TestHarness, height: u16) -> String {
    h.row(height - 1)
}

/// How many times a message containing `part` was posted (the ring folds
/// a repeated message into one entry with a count).
pub fn ring_count(h: &TestHarness, part: &str) -> u32 {
    h.state
        .messages()
        .lock()
        .map(|r| {
            r.entries()
                .iter()
                .filter(|m| m.text().contains(part))
                .map(|m| m.count())
                .sum()
        })
        .unwrap_or(0)
}
