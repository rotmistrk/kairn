//! Whether kairn reports its state to iTerm2 (`terminal.iterm2`).

use std::env;

/// `terminal.iterm2`: `auto` (default) reports when kairn runs in iTerm2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ItermMode {
    #[default]
    Auto,
    On,
    Off,
}

impl ItermMode {
    /// Parse the value of `set terminal.iterm2`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "auto" => Some(Self::Auto),
            "on" => Some(Self::On),
            "off" => Some(Self::Off),
            _ => None,
        }
    }

    /// Report or not, given the environment (`LC_TERMINAL`, `TERM_PROGRAM`).
    pub fn enabled(self) -> bool {
        match self {
            Self::On => true,
            Self::Off => false,
            Self::Auto => runs_in_iterm(
                env::var("LC_TERMINAL").ok().as_deref(),
                env::var("TERM_PROGRAM").ok().as_deref(),
            ),
        }
    }
}

/// iTerm2 says who it is in `LC_TERMINAL` (passed on through ssh and tmux) or
/// `TERM_PROGRAM` (directly). Inside a long-lived tmux these can be stale.
pub fn runs_in_iterm(lc_terminal: Option<&str>, term_program: Option<&str>) -> bool {
    lc_terminal == Some("iTerm2") || term_program == Some("iTerm.app")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iterm_is_recognised_from_either_variable() {
        assert!(runs_in_iterm(Some("iTerm2"), Some("tmux")), "inside tmux in iTerm2");
        assert!(runs_in_iterm(None, Some("iTerm.app")));
        assert!(!runs_in_iterm(None, Some("Apple_Terminal")));
        assert!(!runs_in_iterm(None, None));
    }

    #[test]
    fn on_and_off_ignore_the_environment() {
        assert!(ItermMode::On.enabled());
        assert!(!ItermMode::Off.enabled());
        assert_eq!(ItermMode::parse("auto"), Some(ItermMode::Auto));
        assert_eq!(ItermMode::parse("yes"), None);
    }
}
