//! McpSearchJob — one MCP `search_project` task.
//!
//! The job owns the grep task (dropping the job cancels it) and the matches
//! the agent has not read yet. Each page hands out at most `max` of them, so
//! a search with a million matches never builds one giant reply.

use std::collections::VecDeque;
use std::sync::Arc;

use serde_json::{json, Value};

use crate::root_paths::RootPaths;
use crate::task_handle::TaskHandle;
use crate::task_output::TaskOutput;
use crate::task_progress::TaskState;
use crate::views::results::ResultEntry;

/// A running or finished search whose matches are read page by page.
pub struct McpSearchJob {
    task: TaskHandle,
    pending: VecDeque<ResultEntry>,
    paths: RootPaths,
}

impl McpSearchJob {
    /// `paths` decides how match locations are shown (`rootName:rel/path`).
    pub(crate) fn new(output: Arc<TaskOutput>, paths: RootPaths) -> Self {
        Self {
            task: TaskHandle::new(output),
            pending: VecDeque::new(),
            paths,
        }
    }

    /// Up to `max` unread matches plus progress. `done` is true once the
    /// search has finished and every match has been handed out.
    pub(crate) fn next_page(&mut self, max: usize) -> Value {
        // Read the state before taking entries: the worker pushes its last
        // batch before it marks the task done, so nothing can be missed.
        let finished = self.task.is_done();
        let (entries, error) = self.task.poll();
        self.pending.extend(entries);
        let take = max.min(self.pending.len());
        let paths = &self.paths;
        let matches: Vec<Value> = self.pending.drain(..take).map(|e| match_json(paths, &e)).collect();
        let progress = self.task.progress();
        let mut page = json!({
            "matches": matches,
            "done": finished && self.pending.is_empty(),
            "stopped": progress.state() == TaskState::Stopped,
            "found": progress.matches(),
            "lines_checked": progress.lines(),
            "elapsed_ms": progress.elapsed().as_millis() as u64,
        });
        if let Some(e) = error {
            page["error"] = json!(e);
        }
        page
    }
}

/// One match for the agent: display location, absolute path, 1-based line.
fn match_json(paths: &RootPaths, e: &ResultEntry) -> Value {
    json!({
        "file": paths.display(&e.path),
        "path": e.path.to_string_lossy(),
        "line": e.line + 1,
        "text": e.text,
    })
}
