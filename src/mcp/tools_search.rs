//! MCP `search_project` tool, MCP-thread side.
//!
//! A new search starts a background grep in kairn, then this thread polls
//! it for up to `WAIT`. A search that finishes in time comes back whole,
//! like a synchronous call. A longer one comes back with what it found so
//! far, `done: false` and a `task_id`; calling again with that `task_id`
//! continues where the last reply stopped. No reply holds more than `limit`
//! matches, but the search itself is never capped.

use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

use super::args::{opt_bool, require_queue, require_str};
use super::commands::{McpAction, McpCommandQueue};

/// Longest wait for matches before replying.
const WAIT: Duration = Duration::from_secs(3);
/// Pause between polls while waiting.
const POLL_GAP: Duration = Duration::from_millis(50);
/// Matches per reply unless the caller asks for another `limit`.
const DEFAULT_LIMIT: u64 = 500;

pub fn tool_search_project(cmd_queue: Option<&McpCommandQueue>, args: &Map<String, Value>) -> Result<Value, String> {
    let queue = require_queue(cmd_queue)?;
    search_project(&|action| queue.send(action), args, WAIT)
}

/// Start, continue, or cancel a search through `send`, waiting at most
/// `wait` for matches.
pub fn search_project(
    send: &dyn Fn(McpAction) -> Result<Value, String>,
    args: &Map<String, Value>,
    wait: Duration,
) -> Result<Value, String> {
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(DEFAULT_LIMIT)
        .max(1) as usize;
    let task_id = match args.get("task_id").and_then(Value::as_u64) {
        Some(task_id) if opt_bool(args, "cancel", false) => return send(McpAction::SearchCancel { task_id }),
        Some(task_id) => task_id,
        None => start(send, args)?,
    };
    collect(send, task_id, limit, wait)
}

fn start(send: &dyn Fn(McpAction) -> Result<Value, String>, args: &Map<String, Value>) -> Result<u64, String> {
    let reply = send(McpAction::SearchProject {
        pattern: require_str(args, "pattern")?.to_string(),
        all_roots: opt_bool(args, "all_roots", false),
    })?;
    reply["task_id"]
        .as_u64()
        .ok_or_else(|| format!("search_project: no task id in {reply}"))
}

/// Poll until the search is done, `limit` matches are in hand, or `wait`
/// has passed; reply with the last page's progress and every match read.
fn collect(
    send: &dyn Fn(McpAction) -> Result<Value, String>,
    task_id: u64,
    limit: usize,
    wait: Duration,
) -> Result<Value, String> {
    let deadline = Instant::now() + wait;
    let mut matches: Vec<Value> = Vec::new();
    loop {
        let max = limit - matches.len();
        let mut page = send(McpAction::SearchPoll { task_id, max })?;
        if let Some(Value::Array(found)) = page.get_mut("matches").map(Value::take) {
            matches.extend(found);
        }
        let done = page["done"].as_bool().unwrap_or(true);
        if done || matches.len() >= limit || Instant::now() >= deadline {
            page["matches"] = Value::Array(matches);
            if !done {
                page["hint"] = json!("More matches follow: call search_project with this task_id (or cancel: true)");
            }
            return Ok(page);
        }
        sleep(POLL_GAP);
    }
}
