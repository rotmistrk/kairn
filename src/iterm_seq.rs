//! Escape sequences kairn sends to iTerm2 (OSC 9, 9;4, 1337 SetUserVar).

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;

/// The iTerm2 progress bar states kairn uses (`OSC 9;4;state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    Clear,
    /// Indeterminate: an agent is working.
    Working,
    Error,
    /// Paused (yellow): an agent waits for the user.
    Waiting,
}

/// `OSC 9;4;state` for `p`.
pub fn progress(p: Progress) -> String {
    let state = match p {
        Progress::Clear => 0,
        Progress::Error => 2,
        Progress::Working => 3,
        Progress::Waiting => 4,
    };
    format!("\x1b]9;4;{state}\x07")
}

/// A notification (`OSC 9;text`). Control characters and `;` are removed.
pub fn notify(text: &str) -> String {
    let clean: String = text.chars().filter(|c| !c.is_control() && *c != ';').collect();
    format!("\x1b]9;{clean}\x07")
}

/// `OSC 1337;SetUserVar=name=base64(value)`, for an iTerm2 status-bar component.
pub fn set_user_var(name: &str, value: &str) -> String {
    format!("\x1b]1337;SetUserVar={name}={}\x07", BASE64_STANDARD.encode(value))
}

/// Wrap `seq` for tmux passthrough (`ESC P tmux; …ESC doubled… ESC \`).
pub fn tmux_wrap(seq: &str) -> String {
    format!("\x1bPtmux;{}\x1b\\", seq.replace('\x1b', "\x1b\x1b"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_states_are_byte_exact() {
        assert_eq!(progress(Progress::Clear), "\x1b]9;4;0\x07");
        assert_eq!(progress(Progress::Error), "\x1b]9;4;2\x07");
        assert_eq!(progress(Progress::Working), "\x1b]9;4;3\x07");
        assert_eq!(progress(Progress::Waiting), "\x1b]9;4;4\x07");
    }

    #[test]
    fn a_notification_cannot_break_out_of_its_sequence() {
        assert_eq!(notify("Kiro:review finished"), "\x1b]9;Kiro:review finished\x07");
        assert_eq!(notify("a\x07b;c\x1b"), "\x1b]9;abc\x07");
    }

    #[test]
    fn user_vars_are_base64() {
        assert_eq!(
            set_user_var("kairn_status", "1 waiting"),
            "\x1b]1337;SetUserVar=kairn_status=MSB3YWl0aW5n\x07"
        );
    }

    #[test]
    fn tmux_wrapping_doubles_every_escape() {
        assert_eq!(tmux_wrap("\x1b]9;4;3\x07"), "\x1bPtmux;\x1b\x1b]9;4;3\x07\x1b\\");
    }
}
