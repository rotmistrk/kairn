//! The hook kairn adds to Kiro agents: it tells kairn the session id of the tab.
//!
//! Runs `kairn --report-event` on `UserPromptSubmit`. A failing hook command
//! blocks the prompt and its stdout goes to the model, so the command always
//! exits 0 and does nothing outside kairn (no `KAIRN_TAB`).

use std::env;

use serde_json::{json, Map, Value};

/// Name of our entry in the array form.
const HOOK_NAME: &str = "kairn-prompt";

/// Marks our command in the 2.x object form, which has no names.
const COMMAND_MARK: &str = "--report-event";

/// Seconds Kiro waits for the hook.
const HOOK_TIMEOUT: u64 = 5;

/// Path of the running kairn, for agent files.
pub(super) fn current_bin() -> String {
    env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| "kairn".to_owned())
}

/// Quote `s` for `sh`: single quotes, embedded quotes escaped.
fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// The shell command of the hook.
pub(super) fn hook_command(bin: &str) -> String {
    format!("[ -z \"$KAIRN_TAB\" ] || {} {COMMAND_MARK}; exit 0", shell_quote(bin))
}

fn array_entry(command: &str) -> Value {
    json!({
        "name": HOOK_NAME,
        "trigger": "UserPromptSubmit",
        "action": {"type": "command", "command": command},
        "timeout": HOOK_TIMEOUT,
    })
}

fn is_our_array_entry(entry: &Value) -> bool {
    entry.get("name").and_then(Value::as_str) == Some(HOOK_NAME)
}

fn is_our_object_entry(entry: &Value) -> bool {
    entry
        .get("command")
        .and_then(Value::as_str)
        .is_some_and(|c| c.contains(COMMAND_MARK))
}

/// Add our hook to `agent`, keeping the hooks it already has. Running it
/// again replaces our earlier entry instead of adding another.
pub(super) fn install_hooks(agent: &mut Map<String, Value>, bin: &str) {
    let command = hook_command(bin);
    match agent.get_mut("hooks") {
        Some(Value::Array(list)) => {
            list.retain(|h| !is_our_array_entry(h));
            list.push(array_entry(&command));
        }
        Some(Value::Object(by_trigger)) => {
            let entry = by_trigger.entry("userPromptSubmit").or_insert_with(|| json!([]));
            if let Some(list) = entry.as_array_mut() {
                list.retain(|h| !is_our_object_entry(h));
                list.push(json!({"command": command}));
            }
        }
        _ => {
            agent.insert("hooks".to_string(), json!([array_entry(&command)]));
        }
    }
}

/// True when the agent JSON runs exactly our hook command for `bin`.
pub(super) fn has_current_hook(agent: &Value, bin: &str) -> bool {
    let command = hook_command(bin);
    agent
        .get("hooks")
        .is_some_and(|h| h.to_string().contains(&Value::String(command).to_string()))
}

/// True when the agent JSON already carries our hook.
pub(super) fn has_hook(agent: &Value) -> bool {
    agent.get("hooks").is_some_and(|h| h.to_string().contains(COMMAND_MARK))
}

#[cfg(test)]
#[path = "agent_hooks_tests.rs"]
mod tests;
