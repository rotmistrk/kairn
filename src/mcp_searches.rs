//! McpSearches — the `search_project` tasks an agent can still read from.
//!
//! A task leaves the registry when its last page has been read, when the
//! agent cancels it, or when too many newer tasks push it out (setting
//! `mcp.search-tasks`). Leaving drops the job, which stops its worker and
//! frees its matches.

use std::collections::VecDeque;

use serde_json::{json, Value};

use crate::mcp_search_job::McpSearchJob;

/// Search tasks by id, oldest first.
#[derive(Default)]
pub struct McpSearches {
    jobs: VecDeque<(u64, McpSearchJob)>,
    next_id: u64,
}

impl McpSearches {
    /// Keep `job` and return its task id. With `max_tasks` tasks kept
    /// already, the oldest are dropped first.
    pub(crate) fn start(&mut self, job: McpSearchJob, max_tasks: usize) -> u64 {
        self.next_id += 1;
        while !self.jobs.is_empty() && self.jobs.len() >= max_tasks {
            if let Some((id, _)) = self.jobs.pop_front() {
                log::warn!("search_project: dropped unread task {id} to start a new one");
            }
        }
        self.jobs.push_back((self.next_id, job));
        self.next_id
    }

    /// The next page of task `id`; a finished, fully read task is removed.
    pub(crate) fn page(&mut self, id: u64, max: usize) -> Result<Value, String> {
        let pos = self.position(id)?;
        let mut page = self.jobs[pos].1.next_page(max);
        if page["done"].as_bool() == Some(true) {
            self.jobs.remove(pos);
        }
        page["task_id"] = json!(id);
        Ok(page)
    }

    /// Stop task `id` and forget its unread matches.
    pub(crate) fn cancel(&mut self, id: u64) -> Result<Value, String> {
        let pos = self.position(id)?;
        self.jobs.remove(pos);
        Ok(json!({"task_id": id, "cancelled": true}))
    }

    fn position(&self, id: u64) -> Result<usize, String> {
        self.jobs
            .iter()
            .position(|(job_id, _)| *job_id == id)
            .ok_or_else(|| format!("No search task {id}: it finished, was cancelled, or was replaced by newer ones"))
    }
}

#[cfg(test)]
#[path = "mcp_searches_tests.rs"]
mod tests;
