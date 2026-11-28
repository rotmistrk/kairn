//! Integration tests for MCP Tier 5 — build tools.

mod helpers;

use helpers::{temp_project, TestHarness};

use kairn::mcp::commands::{McpAction, McpCommandQueue, McpRequest};
use txv_core::run::Waker;

/// Push an MCP action and trigger drain via dispatch_command.
fn exec_mcp_action(h: &mut TestHarness, action: McpAction) -> Result<serde_json::Value, String> {
    let queue = h.state.mcp_commands().as_ref().unwrap();
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    if let Ok(mut q) = queue.queue_handle().lock() {
        q.push_back(McpRequest::new(action, tx));
    }
    h.dispatch_command(kairn::commands::CM_CURSOR_MOVED, Some(Box::new((0u32, 0u32))));
    rx.recv().map_err(|e| e.to_string())?
}

#[test]
fn mcp_get_build_errors_returns_empty() {
    let dir = temp_project(&[("dummy.txt", "")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    let result = exec_mcp_action(&mut h, McpAction::GetBuildErrors);
    assert!(result.is_ok());
    let val = result.unwrap();
    let errors = val["errors"].as_array().unwrap();
    assert!(errors.is_empty(), "Expected no build errors initially");
}
