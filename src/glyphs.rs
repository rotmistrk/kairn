//! Glyph sets for chrome rendering.
//! Default: Nerd Font. Future: configurable via .kairnrc "glyphs": "ascii".

pub struct Glyphs {
    pub(crate) tab_left: &'static str,
    pub(crate) tab_right: &'static str,
    pub(crate) dropdown_arrow: &'static str,
    pub(crate) badge_left: &'static str,
    pub(crate) badge_right: &'static str,
    pub(crate) check: &'static str,
    pub(crate) cross: &'static str,
    /// Before the git branch name in the status bar.
    pub(crate) branch: &'static str,
    /// Tab badge of a terminal in scroll mode.
    pub(crate) scroll: &'static str,
    /// The same, when new output arrived meanwhile.
    pub(crate) scroll_new: &'static str,
    /// Tab badge: the program reported an error or a failed command.
    pub(crate) signal_error: &'static str,
    /// Tab badge: the program waits for the user.
    pub(crate) signal_input: &'static str,
    /// Tab badge: finished or notified while not looking.
    pub(crate) signal_unread: &'static str,
    /// Gutter mark beside the diagram the cursor is on.
    pub(crate) block_mark: &'static str,
}

/// Nerd Font / Powerline glyphs (default).
pub const NERD: Glyphs = Glyphs {
    tab_left: "\u{E0B6}",  //
    tab_right: "\u{E0B4}", //
    dropdown_arrow: "▾",
    badge_left: "\u{E0B6}",
    badge_right: "\u{E0B4}",
    check: "✓",
    cross: "✗",
    branch: "\u{E0A0}",
    scroll: "⇅",
    scroll_new: "⇅•",
    signal_error: "✗",
    signal_input: "⏸",
    signal_unread: "◆",
    block_mark: "▌",
};

/// ASCII-safe fallback.
pub const ASCII: Glyphs = Glyphs {
    tab_left: "[",
    tab_right: "]",
    dropdown_arrow: "v",
    badge_left: "(",
    badge_right: ")",
    check: "[x]",
    cross: "[ ]",
    branch: "git:",
    scroll: "^v",
    scroll_new: "^v*",
    signal_error: "x",
    signal_input: "?",
    signal_unread: "*",
    block_mark: "|",
};

/// Active glyph set. TODO: make configurable via .kairnrc.
pub fn glyphs() -> &'static Glyphs {
    &NERD
}
