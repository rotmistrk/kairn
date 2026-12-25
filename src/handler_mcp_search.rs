//! MCP search_project, UI side: start a background grep and hand out its
//! matches page by page. Every call returns at once; the MCP thread does the
//! waiting (see `mcp::tools_search`), so the UI never blocks on a search.

use std::path::PathBuf;

use regex::RegexBuilder;
use serde_json::{json, Value};
use txv_core::run::Waker;

use crate::grep::grep_regex;
use crate::handler::AppState;
use crate::mcp::commands::McpAction;
use crate::mcp_search_job::McpSearchJob;
use crate::root_paths::RootPaths;

/// Run a SearchProject / SearchPoll / SearchCancel action.
pub fn dispatch_mcp_search(action: &McpAction, state: &mut AppState) -> Result<Value, String> {
    match action {
        McpAction::SearchProject { pattern, all_roots } => search_start(state, pattern, *all_roots),
        McpAction::SearchPoll { task_id, max } => state.mcp_mut().searches_mut().page(*task_id, *max),
        McpAction::SearchCancel { task_id } => state.mcp_mut().searches_mut().cancel(*task_id),
        McpAction::SearchSettings => Ok(state.settings().mcp_search().to_json()),
        _ => Err("Not a search action".to_string()),
    }
}

/// Start searching for `pattern` (a regex); returns `{"task_id": n}`.
fn search_start(state: &mut AppState, pattern: &str, all_roots: bool) -> Result<Value, String> {
    let re = RegexBuilder::new(pattern)
        .build()
        .map_err(|e| format!("Invalid regex: {e}"))?;
    let roots: Vec<PathBuf> = if all_roots {
        state.roots().paths().iter().map(|p| p.to_path_buf()).collect()
    } else {
        vec![state.root_dir().clone()]
    };
    // The MCP thread polls; nothing on the UI side needs waking.
    let output = grep_regex(re, &roots, &state.scripting().scan_limits(), Waker::noop())?;
    let job = McpSearchJob::new(output, RootPaths::from_roots(state.roots()));
    let max_tasks = state.settings().mcp_search().max_tasks();
    let id = state.mcp_mut().searches_mut().start(job, max_tasks);
    Ok(json!({"task_id": id}))
}
