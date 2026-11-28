//! MCP `search_project` schema.

use serde_json::{json, Value};

/// Schema of `search_project`: start a search, or continue / cancel one.
pub fn search_project_definition() -> Value {
    json!({
        "name": "search_project",
        "description": "Search project files for a regex pattern (respects .gitignore, no result cap). \
            Waits up to mcp.search-wait-ms (default 3000): a search that finishes in time returns \
            all matches with done: true. Otherwise the reply has the matches found so far, done: false \
            and a task_id; call again with that task_id for more, or with task_id and cancel: true to \
            stop. A reply holds at most `limit` matches. Each match has file (rootName:relative/path \
            with several roots), path (absolute), line (1-based) and text.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "pattern": {"type": "string", "description": "Regex to search for (required to start a search)"},
                "all_roots": {"type": "boolean", "description": "Search all roots (default: primary only)"},
                "task_id": {"type": "integer", "description": "Continue this search instead of starting one"},
                "cancel": {"type": "boolean", "description": "With task_id: stop the search"},
                "limit": {"type": "integer", "description": "Most matches in one reply (default: mcp.search-limit)"}
            }
        }
    })
}
