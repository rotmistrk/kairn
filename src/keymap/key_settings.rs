//! The `keys.*` settings: shorthands for `keymap bind global ...`.

use txv_core::keymap::KeySeq;

use super::defaults::{parse_action, GLOBAL};
use super::registry::BindingRegistry;

/// (setting, the default key it replaces ("" = none), action).
pub const KEY_SETTINGS: &[(&str, &str, &str)] = &[
    ("keys.help", "F1", "help"),
    ("keys.tree", "F2", "focus-panel 0"),
    ("keys.main", "F3", "focus-panel 1"),
    ("keys.term", "F4", "focus-panel 2"),
    ("keys.zoom", "F5", "zoom"),
    ("keys.messages", "F6", "messages"),
    ("keys.quit", "C-q", "quit"),
    ("keys.scroll", "C-S-Up", "scroll"),
    ("keys.subpanel_move", "C-M-w", "move-tab"),
    ("keys.subpanel_grow", "", "grow-subpanel"),
    ("keys.subpanel_shrink", "", "shrink-subpanel"),
    ("keys.peek", "", "peek"),
];

/// The setting that moves the subpanel menu, and its default prefix.
pub const PREFIX_SETTING: (&str, &str) = ("keys.subpanel_focus", "C-w");

/// Every `keys.*` setting name.
pub fn setting_names() -> impl Iterator<Item = &'static str> {
    KEY_SETTINGS.iter().map(|(var, _, _)| *var).chain([PREFIX_SETTING.0])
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
    let Some((_, default_key, action)) = KEY_SETTINGS.iter().find(|(v, _, _)| *v == var) else {
        return Err(format!("unknown key setting '{var}'"));
    };
    let target = parse_action(action);
    let old = if default_key.is_empty() {
        new.clone()
    } else {
        KeySeq::parse(default_key).map_err(|e| format!("{var}: {e}"))?
    };
    reg.move_key(GLOBAL, &old, &new, &target)
        .map_err(|e| format!("{var}: {e}"))
}
