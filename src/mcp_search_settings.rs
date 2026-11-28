//! McpSearchSettings — how MCP `search_project` waits and pages (settings
//! `mcp.search-wait-ms`, `mcp.search-limit`, `mcp.search-tasks`).

use std::time::Duration;

use serde_json::{json, Value};

/// Wait before replying, matches per reply, and unread tasks kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct McpSearchSettings {
    wait: Duration,
    reply_limit: usize,
    max_tasks: usize,
}

impl McpSearchSettings {
    /// `reply_limit` and `max_tasks` are at least 1; `wait` may be zero
    /// (reply with whatever is found at once).
    pub fn new(wait: Duration, reply_limit: usize, max_tasks: usize) -> Self {
        Self {
            wait,
            reply_limit: reply_limit.max(1),
            max_tasks: max_tasks.max(1),
        }
    }

    pub fn wait(&self) -> Duration {
        self.wait
    }

    pub fn reply_limit(&self) -> usize {
        self.reply_limit
    }

    pub fn max_tasks(&self) -> usize {
        self.max_tasks
    }

    /// Sent from the UI thread to the MCP thread.
    pub fn to_json(&self) -> Value {
        json!({
            "wait_ms": self.wait.as_millis() as u64,
            "limit": self.reply_limit,
            "tasks": self.max_tasks,
        })
    }

    /// Read back what `to_json` wrote.
    pub fn from_json(v: &Value) -> Result<Self, String> {
        let field = |key: &str| {
            v[key]
                .as_u64()
                .ok_or_else(|| format!("search settings: no '{key}' in {v}"))
        };
        Ok(Self::new(
            Duration::from_millis(field("wait_ms")?),
            field("limit")? as usize,
            field("tasks")? as usize,
        ))
    }
}
