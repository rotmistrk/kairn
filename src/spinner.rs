//! Busy spinner shared by tab badges (PTY activity, running searches).
//!
//! The frame follows the wall clock, so the spinner turns at the same speed
//! whether the UI is idle or flooded with events.

use std::time::{SystemTime, UNIX_EPOCH};

/// Animated spinner frames.
const FRAMES: [char; 4] = ['◐', '◑', '◒', '◓'];

/// Milliseconds each frame stays on screen.
const FRAME_MS: u128 = 800;

/// Spinner frame for now.
pub fn spinner_frame() -> char {
    // A clock before 1970 only freezes the spinner.
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    frame_at(ms)
}

/// Spinner frame `ms` milliseconds after the epoch.
fn frame_at(ms: u128) -> char {
    FRAMES[(ms / FRAME_MS) as usize % FRAMES.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_changes_every_frame_ms_and_cycles() {
        assert_eq!(frame_at(0), '◐');
        assert_eq!(frame_at(FRAME_MS - 1), '◐');
        assert_eq!(frame_at(FRAME_MS), '◑');
        assert_eq!(frame_at(3 * FRAME_MS), '◓');
        assert_eq!(frame_at(4 * FRAME_MS), '◐');
    }
}
