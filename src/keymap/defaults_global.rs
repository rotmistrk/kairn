//! Default bindings of class `global` (status bar and workspace keys).
//!
//! The plain characters (`≠`, `«`, `ƒ`, `º`, ...) are what macOS terminals
//! send for Option+key when Option is not Meta.

/// (keys, action [number]).
pub const GLOBAL_KEYS: &[(&str, &str)] = &[
    ("F1", "help"),
    ("F2", "focus-panel 0"),
    ("F3", "focus-panel 1"),
    ("F4", "focus-panel 2"),
    ("F5", "zoom"),
    ("F6", "messages"),
    ("C-q", "quit"),
    ("C-z", "suspend"),
    ("C-d", "diff"),
    ("C-l", "repaint"),
    ("C-S-Up", "scroll"),
    ("M-x", "command-mode"),
    ("≈", "command-mode"),
    ("C-p", "find-file"),
    ("C-t", "find-symbol"),
    ("M-,", "toggle-tree"),
    ("M-.", "toggle-tools"),
    ("M-/", "zoom"),
    ("M-\\", "layout-cycle"),
    ("«", "layout-cycle"),
    ("C-S-Left", "focus-left"),
    ("C-S-Right", "focus-right"),
    ("M-S-Right", "grow-h"),
    ("M-S-Left", "shrink-h"),
    ("M-S-Down", "grow-v"),
    ("M-S-Up", "shrink-v"),
    ("≠", "grow-subpanel"),
    ("–", "shrink-subpanel"),
    ("M-;", "tab-next"),
    ("M-'", "tab-prev"),
    ("M-w", "tab-close"),
    ("C-M-w", "move-tab"),
    ("C-M-Left", "move-tab-left"),
    ("C-M-Right", "move-tab-right"),
    ("C-S-Down", "tab-dropdown"),
    ("M-0", "tab-dropdown"),
    ("º", "tab-dropdown"),
    ("C-w s", "split-h"),
    ("C-w v", "split-v"),
    ("C-w c", "close-subpanel"),
    ("C-w o", "close-other"),
    ("C-w w", "cycle-subpanel"),
    ("C-w m", "move-tab"),
    ("C-w +", "grow-subpanel"),
    ("C-w -", "shrink-subpanel"),
    ("C-w =", "equalize"),
    ("M-d", "diagram-flip"),
    ("∂", "diagram-flip"),
];

/// Option+1..9 on macOS (Alt+1..9 elsewhere): switch to tab 1..9.
pub const MAC_DIGITS: [char; 9] = ['¡', '™', '£', '¢', '∞', '§', '¶', '•', 'ª'];

/// The tab-switching bindings: `M-1` / `¡` → `activate-tab 0`, ...
pub fn tab_digit_keys() -> Vec<(String, String)> {
    let mut keys = Vec::new();
    for (i, mac) in MAC_DIGITS.iter().enumerate() {
        let action = format!("activate-tab {i}");
        keys.push((format!("M-{}", i + 1), action.clone()));
        keys.push((mac.to_string(), action));
    }
    keys
}
