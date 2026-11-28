//! Integration tests for MCP Tier 5 — build tools.

mod helpers;

use helpers::{temp_project, TestHarness};

use kairn::mcp::commands::{McpAction, McpCommandQueue};
use txv_core::run::Waker;

#[test]
fn mcp_get_build_errors_returns_empty() {
    let dir = temp_project(&[("dummy.txt", "")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    let result = h.exec_mcp(McpAction::GetBuildErrors);
    assert!(result.is_ok());
    let val = result.unwrap();
    let errors = val["errors"].as_array().unwrap();
    assert!(errors.is_empty(), "Expected no build errors initially");
}
