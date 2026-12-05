//! The `keys.*` and `git.*` settings: shorthands for `keymap bind`.

use txv_core::keymap::KeySeq;

use super::defaults::{parse_action, GLOBAL};
use super::registry::BindingRegistry;

/// (setting, class, the default key it replaces ("" = none), action).
pub const KEY_SETTINGS: &[(&str, &str, &str, &str)] = &[
    ("keys.help", GLOBAL, "F1", "help"),
    ("keys.tree", GLOBAL, "F2", "focus-panel 0"),
    ("keys.main", GLOBAL, "F3", "focus-panel 1"),
    ("keys.term", GLOBAL, "F4", "focus-panel 2"),
    ("keys.zoom", GLOBAL, "F5", "zoom"),
    ("keys.messages", GLOBAL, "F6", "messages"),
    ("keys.quit", GLOBAL, "C-q", "quit"),
    ("keys.scroll", GLOBAL, "C-S-Up", "scroll"),
    ("keys.subpanel_move", GLOBAL, "C-M-w", "move-tab"),
    ("keys.subpanel_grow", GLOBAL, "", "grow-subpanel"),
    ("keys.subpanel_shrink", GLOBAL, "", "shrink-subpanel"),
    ("keys.peek", GLOBAL, "", "peek"),
    ("git.stage", "git", "s", "stage"),
    ("git.unstage", "git", "u", "unstage"),
    ("git.untrack", "git", "x", "untrack"),
    ("git.commit", "git", "c", "commit"),
];

/// The setting that moves the subpanel menu, and its default prefix.
pub const PREFIX_SETTING: (&str, &str) = ("keys.subpanel_focus", "C-w");

/// Every `keys.*` setting name.
pub fn setting_names() -> impl Iterator<Item = &'static str> {
    KEY_SETTINGS.iter().map(|(var, _, _, _)| *var).chain([PREFIX_SETTING.0])
}

/// Apply `set <var> <value>`: the action's default key is replaced by `value`.
pub fn apply_key_setting(reg: &mut BindingRegistry, var: &str, value: &str) -> Result<(), String> {
    let new = KeySeq::parse(value).map_err(|e| format!("{var}: {e}"))?;
    if var == PREFIX_SETTING.0 {
        let old = KeySeq::parse(PREFIX_SETTING.1).map_err(|e| format!("{var}: {e}"))?;
        return reg
            .rename_prefix(GLOBAL, &old, &new)
            .map(|_| ())
            .map_err(|e| format!("{var}: {e}"));
    }
    let Some((_, class, default_key, action)) = KEY_SETTINGS.iter().find(|(v, _, _, _)| *v == var) else {
        return Err(format!("unknown key setting '{var}'"));
    };
    let target = parse_action(action);
    let old = if default_key.is_empty() {
        new.clone()
    } else {
        KeySeq::parse(default_key).map_err(|e| format!("{var}: {e}"))?
    };
    reg.move_key(class, &old, &new, &target)
        .map_err(|e| format!("{var}: {e}"))
}
