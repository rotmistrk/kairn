// Marker for mcp-lint: #[cfg(test)]
use serde_json::json;

use super::*;

#[test]
fn a_file_tool_names_the_file() {
    let e = json!({"tool_name": "Edit", "tool_input": {"file_path": "src/main.rs", "old_string": "a"}});
    assert_eq!(tool_detail(&e), "Edit src/main.rs");
}

#[test]
fn a_shell_tool_shows_the_first_line_of_the_command() {
    let e = json!({"tool_name": "Bash", "tool_input": {"command": "cargo test\necho done"}});
    assert_eq!(tool_detail(&e), "Bash cargo test");
}

#[test]
fn a_tool_without_known_input_is_just_its_name() {
    assert_eq!(
        tool_detail(&json!({"tool_name": "TodoWrite", "tool_input": {"todos": []}})),
        "TodoWrite"
    );
}

#[test]
fn an_event_without_a_tool_has_no_detail() {
    assert_eq!(tool_detail(&json!({"hook_event_name": "Stop"})), "");
}

#[test]
fn a_long_detail_is_cut_on_a_character_boundary() {
    let e = json!({"tool_name": "Bash", "tool_input": {"command": "é".repeat(100)}});
    let text = tool_detail(&e);
    assert_eq!(text.chars().count(), MAX_CHARS + 1);
    assert!(text.ends_with('…'));
}
