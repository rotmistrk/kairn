//! MCP snapshot refresh: copy tabs, terminals and messages into the shared
//! snapshot the MCP server reads.
//!
//! Read tools ask for a refresh (`McpAction::RefreshSnapshot`) before they
//! read, so agents see the state of this moment; the event loop also
//! refreshes it once a second for readers without the command queue.

use std::time::Instant;

use serde_json::{json, Value};
use txv_core::program::CommandContext;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::handler::{downcast_desktop, AppState};
use crate::handler_drain::refresh_plugins;
use crate::mcp::collect::{collect_messages, collect_snapshot, collect_terminal_content};

/// Copy the current tabs, terminals and messages into the shared snapshot.
pub fn refresh_mcp_snapshot(desktop: &mut TiledWorkspace, state: &AppState) -> Result<Value, String> {
    let Some(arc) = state.mcp().snapshot() else {
        return Err("No MCP snapshot to refresh".to_string());
    };
    let mut snap = collect_snapshot(desktop);
    snap.terminals = collect_terminal_content(desktop);
    snap.messages = collect_messages(&state.messages);
    match arc.lock() {
        Ok(mut locked) => *locked = snap,
        Err(_) => {
            log::error!("MCP snapshot mutex poisoned");
            return Err("MCP snapshot unavailable".to_string());
        }
    }
    Ok(json!({"refreshed": true}))
}

/// Periodic work on real time: the snapshot once a second, plugin rescans
/// every few seconds, however fast or slow events arrive.
pub fn run_periodic(ctx: &mut CommandContext, state: &mut AppState) {
    let now = Instant::now();
    if state.mcp().snapshot().is_some() && state.mcp_mut().snapshot_refresh_due(now) {
        if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
            if let Err(e) = refresh_mcp_snapshot(desktop, state) {
                log::warn!("MCP snapshot: {e}");
            }
        }
    }
    if state.scripting_mut().plugin_rescan_due(now) {
        refresh_plugins(ctx, state);
    }
}
