//! Config: Claude Code settings (`claude.cmd`, `claude.sop`).

use rusticle::interpreter::Interpreter;

use crate::settings::AppSettings;

/// Read the Claude Code settings set by the config script. A bad value is
/// reported (logged at WARN) and the default stays.
pub(crate) fn extract_claude_settings(interp: &Interpreter, settings: &mut AppSettings) {
    if let Some(val) = interp.get_var("claude.cmd") {
        let words: Vec<String> = val
            .as_list()
            .map(|items| items.iter().map(|i| i.as_str().to_string()).collect())
            .unwrap_or_default();
        if words.is_empty() {
            log::warn!("config: claude.cmd must be a non-empty list; using the default");
        } else {
            settings.claude_mut().set_cmd(words);
        }
    }
    if let Some(val) = interp.get_var("claude.sop") {
        match val.as_str().as_ref() {
            "on" | "true" | "1" => settings.claude_mut().set_sop(true),
            "off" | "false" | "0" => settings.claude_mut().set_sop(false),
            other => log::warn!("config: claude.sop must be on or off, not {other:?}"),
        }
    }
}
