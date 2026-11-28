//! MCP HighlightCode — verifies no crash when highlighting lines.

mod helpers;

use helpers::{temp_project, TestHarness};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use txv_core::run::Waker;

#[test]
fn highlight_code_no_crash() {
    let content = (1..=10).map(|i| format!("line {i}\n")).collect::<String>();
    let dir = temp_project(&[("code.rs", &content)]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    let result = h.exec_mcp(McpAction::HighlightCode {
        path: "code.rs".to_string(),
        ranges: vec![(3, 5)],
    });
    assert!(result.is_ok(), "HighlightCode failed: {result:?}");
    let val = result.unwrap();
    assert_eq!(val["highlighted"], "code.rs");
    assert_eq!(val["ranges"], 1);
}
