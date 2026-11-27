//! Busy spinner shared by tab badges (PTY activity, running searches).

/// Animated spinner frames.
const FRAMES: [char; 4] = ['◐', '◑', '◒', '◓'];

/// Ticks each frame stays on screen.
const TICKS_PER_FRAME: u16 = 16;

/// Spinner frame for UI tick `tick`.
pub fn spinner_frame(tick: u16) -> char {
    FRAMES[usize::from(tick / TICKS_PER_FRAME) % FRAMES.len()]
}
