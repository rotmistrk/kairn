// Marker for mcp-lint: #[cfg(test)]
//! MCP search_project: answers at once when the search is quick, otherwise
//! returns a task to continue; replies are paged, the search is not capped.

mod helpers;

use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::mpsc::sync_channel;
use std::time::Duration;

use helpers::{temp_project, TestHarness};
use kairn::commands::CM_CURSOR_MOVED;
use kairn::mcp::commands::{McpAction, McpCommandQueue, McpRequest};
use kairn::mcp::tools_search::search_project;
use kairn::settings::McpSearchSettings;
use regex::Regex;
use serde_json::{json, Map, Value};
use tempfile::TempDir;
use txv_core::run::Waker;

/// Real sources and docs from this repository: hundreds of lines each.
const FILES: [(&str, &str); 4] = [
    ("src/grep_worker.rs", include_str!("../src/grep_worker.rs")),
    ("src/root_paths.rs", include_str!("../src/root_paths.rs")),
    ("src/task_output.rs", include_str!("../src/task_output.rs")),
    ("doc/tcl-reference.md", include_str!("../doc/tcl-reference.md")),
];
const WAIT: Duration = Duration::from_secs(10);

fn project() -> (TempDir, RefCell<TestHarness>) {
    project_with(McpSearchSettings::new(WAIT, 500, 8))
}

/// A project whose `mcp.search-*` settings are `search`.
fn project_with(search: McpSearchSettings) -> (TempDir, RefCell<TestHarness>) {
    let dir = temp_project(&FILES);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    h.state.settings_mut().set_mcp_search(search);
    (dir, RefCell::new(h))
}

/// Deliver one action the way the MCP thread does, then let the UI drain it.
fn send(h: &RefCell<TestHarness>, action: McpAction) -> Result<Value, String> {
    let mut h = h.borrow_mut();
    let (tx, rx) = sync_channel(1);
    let queue = h.state.mcp_commands().as_ref().ok_or("no MCP queue")?;
    queue
        .queue_handle()
        .lock()
        .map_err(|e| e.to_string())?
        .push_back(McpRequest::new(action, tx));
    h.dispatch_command(CM_CURSOR_MOVED, Some(Box::new((0u32, 0u32))));
    rx.recv().map_err(|e| e.to_string())?
}

fn call(h: &RefCell<TestHarness>, args: Value) -> Result<Value, String> {
    let args: Map<String, Value> = args.as_object().cloned().unwrap_or_default();
    search_project(&|action| send(h, action), &args)
}

/// (file, 1-based line) of every line in FILES matching `pattern`.
fn expected(pattern: &str) -> Vec<(String, u64)> {
    let re = Regex::new(pattern).unwrap_or_else(|e| panic!("{pattern}: {e}"));
    let mut all: Vec<(String, u64)> = FILES
        .iter()
        .flat_map(|(file, text)| {
            text.lines()
                .enumerate()
                .filter(|(_, line)| re.is_match(line))
                .map(|(i, _)| (file.to_string(), i as u64 + 1))
        })
        .collect();
    all.sort();
    all
}

fn locations(reply: &Value) -> Vec<(String, u64)> {
    let matches = reply["matches"]
        .as_array()
        .unwrap_or_else(|| panic!("no matches in {reply}"));
    matches
        .iter()
        .map(|m| {
            (
                m["file"].as_str().unwrap_or_default().to_string(),
                m["line"].as_u64().unwrap_or(0),
            )
        })
        .collect()
}

#[test]
fn quick_search_returns_every_match_at_once() {
    let (_dir, h) = project();
    let want = expected(r"\bfn\b");
    assert!(want.len() > 30, "only {} fn lines in the fixture", want.len());
    let reply = call(&h, json!({"pattern": r"\bfn\b"})).unwrap_or_else(|e| panic!("search: {e}"));
    assert_eq!(reply["done"], true, "reply: {reply}");
    assert!(reply.get("hint").is_none());
    let mut got = locations(&reply);
    got.sort();
    assert_eq!(got, want);
    assert_eq!(reply["found"], want.len() as u64);

    let first = &reply["matches"][0];
    let file = first["file"].as_str().unwrap_or_default();
    let path = first["path"].as_str().unwrap_or_default();
    assert!(path.ends_with(file), "absolute path {path} must end with {file}");
    let text = FILES
        .iter()
        .find(|(f, _)| *f == file)
        .map(|(_, t)| *t)
        .unwrap_or_default();
    let line = first["line"].as_u64().unwrap_or(0) as usize;
    assert_eq!(first["text"].as_str(), text.lines().nth(line - 1));
}

#[test]
fn large_result_is_paged_through_its_task_id() {
    let (_dir, h) = project();
    let pattern = r"\S";
    let want = expected(pattern);
    assert!(want.len() > 300, "fixture has {} non-blank lines", want.len());
    let mut reply = call(&h, json!({"pattern": pattern, "limit": 64})).unwrap_or_else(|e| panic!("start: {e}"));
    let task_id = reply["task_id"]
        .as_u64()
        .unwrap_or_else(|| panic!("no task_id in {reply}"));
    let mut got: Vec<(String, u64)> = Vec::new();
    loop {
        let page = locations(&reply);
        assert!(page.len() <= 64, "page of {} exceeds limit 64", page.len());
        got.extend(page);
        if reply["done"] == true {
            break;
        }
        assert!(reply["hint"].is_string(), "unfinished reply must say how to continue");
        reply = call(&h, json!({"task_id": task_id, "limit": 64})).unwrap_or_else(|e| panic!("more: {e}"));
    }
    let unique: HashSet<&(String, u64)> = got.iter().collect();
    assert_eq!(unique.len(), got.len(), "a match was returned twice");
    got.sort();
    assert_eq!(got, want);
    assert!(
        call(&h, json!({"task_id": task_id})).is_err(),
        "finished task must be gone"
    );
}

#[test]
fn cancel_stops_a_search_and_forgets_it() {
    let (_dir, h) = project();
    let reply = call(&h, json!({"pattern": r"\S", "limit": 1})).unwrap_or_else(|e| panic!("start: {e}"));
    assert_eq!(reply["done"], false);
    assert_eq!(locations(&reply).len(), 1);
    let task_id = reply["task_id"]
        .as_u64()
        .unwrap_or_else(|| panic!("no task_id in {reply}"));
    let cancelled = call(&h, json!({"task_id": task_id, "cancel": true})).unwrap_or_else(|e| panic!("cancel: {e}"));
    assert_eq!(cancelled["cancelled"], true);
    let err = call(&h, json!({"task_id": task_id})).err().unwrap_or_default();
    assert!(err.contains("No search task"), "got {err:?}");
}

#[test]
fn bad_requests_are_reported() {
    let (_dir, h) = project();
    let err = call(&h, json!({"pattern": "[invalid"})).err().unwrap_or_default();
    assert!(err.contains("Invalid regex"), "got {err:?}");
    let err = call(&h, json!({"all_roots": true})).err().unwrap_or_default();
    assert!(err.contains("pattern"), "got {err:?}");
}

#[test]
fn reply_size_follows_the_search_limit_setting() {
    let (_dir, h) = project_with(McpSearchSettings::new(WAIT, 40, 8));
    let reply = call(&h, json!({"pattern": r"\S"})).unwrap_or_else(|e| panic!("start: {e}"));
    assert_eq!(locations(&reply).len(), 40, "mcp.search-limit 40 sets the reply size");
    assert_eq!(reply["done"], false);
    // An explicit limit still wins over the setting.
    let task_id = reply["task_id"]
        .as_u64()
        .unwrap_or_else(|| panic!("no task_id in {reply}"));
    let more = call(&h, json!({"task_id": task_id, "limit": 7})).unwrap_or_else(|e| panic!("more: {e}"));
    assert_eq!(locations(&more).len(), 7);
}

#[test]
fn oldest_unread_search_is_dropped_past_the_task_setting() {
    let (_dir, h) = project_with(McpSearchSettings::new(WAIT, 1, 2));
    let ids: Vec<u64> = ["fn", "pub", "use"]
        .iter()
        .map(|p| {
            let reply = call(&h, json!({"pattern": p})).unwrap_or_else(|e| panic!("{p}: {e}"));
            reply["task_id"]
                .as_u64()
                .unwrap_or_else(|| panic!("no task_id in {reply}"))
        })
        .collect();
    assert!(
        call(&h, json!({"task_id": ids[0]})).is_err(),
        "mcp.search-tasks 2 drops the first"
    );
    assert!(call(&h, json!({"task_id": ids[1]})).is_ok());
    assert!(call(&h, json!({"task_id": ids[2]})).is_ok());
}
