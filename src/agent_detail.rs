//! One line on what an agent's tool call does, from a hook's JSON.

use serde_json::Value;

/// Longest detail kept, in characters.
const MAX_CHARS: usize = 60;

/// `Edit src/main.rs`, `Bash cargo test`: the tool and the most telling
/// input. Empty when the event has no tool.
pub fn tool_detail(event: &Value) -> String {
    let Some(tool) = event.get("tool_name").and_then(Value::as_str) else {
        return String::new();
    };
    let input = event.get("tool_input");
    let pick = |key: &str| input.and_then(|i| i.get(key)).and_then(Value::as_str);
    let what = pick("file_path")
        .or_else(|| pick("command"))
        .or_else(|| pick("pattern"))
        .or_else(|| pick("url"))
        .unwrap_or("");
    let first_line = what.lines().next().unwrap_or("");
    let text = format!("{tool} {first_line}");
    let text = text.trim();
    match text.char_indices().nth(MAX_CHARS) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text.to_string(),
    }
}

#[cfg(test)]
#[path = "agent_detail_tests.rs"]
mod tests;
