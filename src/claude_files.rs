//! The files kairn hands Claude Code at launch: hooks, MCP server, SOP.
//!
//! They go to a directory of kairn's own (next to the MCP socket), never into
//! the project or `~/.claude`; `--settings` adds to the user's settings.

use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use crate::mcp::hook_command;

/// The agent SOP, same text Kiro gets as steering.
const SOP: &str = include_str!("../doc/kairn-agent-sop.md");

/// Seconds Claude waits for a hook.
const HOOK_TIMEOUT: u64 = 5;

/// Hook events kairn listens to: they decide the tab's state.
pub const HOOK_EVENTS: [&str; 7] = [
    "SessionStart",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "PermissionRequest",
    "Stop",
    "SessionEnd",
];

/// The `--settings` JSON: every event runs `kairn --report-event`.
pub fn settings_json(bin: &str) -> Value {
    let command = hook_command(bin);
    let mut hooks = serde_json::Map::new();
    for event in HOOK_EVENTS {
        let entry = json!({"hooks": [{"type": "command", "command": command, "timeout": HOOK_TIMEOUT}]});
        hooks.insert(event.to_string(), json!([entry]));
    }
    json!({"hooks": hooks})
}

/// The `--mcp-config` JSON: kairn's MCP server, reached through the tab's `KAIRN_MCP_SOCKET`.
pub fn mcp_json(bin: &str) -> Value {
    json!({"mcpServers": {"kairn": {"command": bin, "args": ["--mcp-connect"]}}})
}

/// Write the files into `dir` and return the launch arguments that load them.
///
/// # Errors
/// A message naming the file that could not be written.
pub fn write_launch_files(dir: &Path, bin: &str, with_sop: bool) -> Result<Vec<String>, String> {
    fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    let mut args = Vec::new();
    let mut put = |name: &str, flag: &str, text: String| -> Result<(), String> {
        let path = dir.join(name);
        fs::write(&path, text).map_err(|e| format!("write {}: {e}", path.display()))?;
        args.push(flag.to_string());
        args.push(path.to_string_lossy().into_owned());
        Ok(())
    };
    put("settings.json", "--settings", settings_json(bin).to_string())?;
    put("mcp.json", "--mcp-config", mcp_json(bin).to_string())?;
    if with_sop {
        put("sop.md", "--append-system-prompt-file", SOP.to_string())?;
    }
    Ok(args)
}

#[cfg(test)]
#[path = "claude_files_tests.rs"]
mod tests;
