//! MCP Split tools — verifies split creation and close.

mod helpers;

use helpers::{temp_project, TestHarness};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use txv_core::run::Waker;

#[test]
fn split_vertical_and_close() {
    let dir = temp_project(&[("main.rs", "fn main() {}\n")]);
    let mut h = TestHarness::with_size(dir.path(), 100, 24);
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    // Open a file first
    h.exec_mcp(McpAction::OpenFile {
        path: "main.rs".to_string(),
    })
    .unwrap();
    h.run_cycles(3);

    // Split vertical
    let result = h.exec_mcp(McpAction::SplitVertical { file: None });
    assert!(result.is_ok(), "SplitVertical failed: {result:?}");
    assert_eq!(result.unwrap()["split"], "vertical");

    // Process the split command
    h.run_cycles(5);
    let screen = h.screen_text();
    // Vertical split should show divider
    assert!(
        screen.contains("│"),
        "should see vertical divider after split. Screen:\n{screen}"
    );

    // Close split
    let result = h.exec_mcp(McpAction::SplitClose);
    assert!(result.is_ok(), "SplitClose failed: {result:?}");
    h.run_cycles(5);
}

#[test]
fn split_horizontal_creates_divider() {
    let dir = temp_project(&[("main.rs", "fn main() {\n    println!(\"hi\");\n}\n")]);
    let mut h = TestHarness::with_size(dir.path(), 80, 24);
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    h.exec_mcp(McpAction::OpenFile {
        path: "main.rs".to_string(),
    })
    .unwrap();
    h.run_cycles(3);

    let result = h.exec_mcp(McpAction::SplitHorizontal { file: None });
    assert!(result.is_ok(), "SplitHorizontal failed: {result:?}");
    assert_eq!(result.unwrap()["split"], "horizontal");
    h.run_cycles(5);

    let screen = h.screen_text();
    assert!(
        screen.contains("────"),
        "should see horizontal divider after split. Screen:\n{screen}"
    );
}
