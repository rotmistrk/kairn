//! MCP-related state extracted from AppState.

use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::interval::Interval;
use crate::mcp::commands::McpCommandQueue;
use crate::mcp::snapshot::McpSnapshot;
use crate::mcp_searches::McpSearches;

/// How often the snapshot is refreshed in the background. Read tools also
/// ask for a fresh one before reading, so this only bounds how stale it gets
/// for readers without the command queue.
const SNAPSHOT_REFRESH: Duration = Duration::from_secs(1);

/// MCP snapshot, command queue, and search tasks.
pub struct McpState {
    /// MCP snapshot (refreshed on request and periodically, for MCP server reads).
    snapshot: Option<Arc<Mutex<McpSnapshot>>>,
    /// MCP command queue for write operations from MCP tools.
    commands: Option<McpCommandQueue>,
    snapshot_refresh: Interval,
    /// Pending confirm reply channel (for tool permission prompts).
    pending_confirm_reply: Option<SyncSender<Result<Value, String>>>,
    /// search_project tasks whose matches the agent has not read yet.
    searches: McpSearches,
}

impl Default for McpState {
    fn default() -> Self {
        Self {
            snapshot: None,
            commands: None,
            snapshot_refresh: Interval::new(SNAPSHOT_REFRESH),
            pending_confirm_reply: None,
            searches: McpSearches::default(),
        }
    }
}

impl McpState {
    pub(crate) fn snapshot(&self) -> &Option<Arc<Mutex<McpSnapshot>>> {
        &self.snapshot
    }

    pub(crate) fn set_snapshot(&mut self, s: Arc<Mutex<McpSnapshot>>) {
        self.snapshot = Some(s);
    }

    pub(crate) fn commands(&self) -> &Option<McpCommandQueue> {
        &self.commands
    }

    pub(crate) fn set_commands(&mut self, q: McpCommandQueue) {
        self.commands = Some(q);
    }

    /// True when the periodic snapshot refresh is due.
    pub(crate) fn snapshot_refresh_due(&mut self, now: Instant) -> bool {
        self.snapshot_refresh.due(now)
    }

    pub(crate) fn take_confirm_reply(&mut self) -> Option<SyncSender<Result<Value, String>>> {
        self.pending_confirm_reply.take()
    }

    pub(crate) fn set_confirm_reply(&mut self, reply: SyncSender<Result<Value, String>>) {
        self.pending_confirm_reply = Some(reply);
    }

    pub(crate) fn searches_mut(&mut self) -> &mut McpSearches {
        &mut self.searches
    }
}
