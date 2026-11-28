//! MCP SetCursor — verifies cursor movement.

mod helpers;

use helpers::{cursor_at, temp_project, TestHarness};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use txv_core::run::Waker;

#[test]
fn set_cursor_moves_to_position() {
    let lines: String = (0..10).map(|i| format!("line {i} content\n")).collect();
    let dir = temp_project(&[("file.rs", &lines)]);
    let mut h = TestHarness::with_size(dir.path(), 80, 24);
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    // Open file
    h.exec_mcp(McpAction::OpenFile {
        path: "file.rs".to_string(),
    })
    .unwrap();
    h.run_cycles(3);

    // Set cursor to line 5, col 3
    let result = h.exec_mcp(McpAction::SetCursor {
        name: "file.rs".to_string(),
        line: 5,
        col: 3,
    });
    assert!(result.is_ok(), "SetCursor failed: {result:?}");
    let val = result.unwrap();
    assert_eq!(val["cursor"]["line"], 5);
    assert_eq!(val["cursor"]["col"], 3);

    // Render and check cursor position
    h.run_cycles(3);
    if let Some((line, col)) = cursor_at(&h) {
        assert_eq!(line, 5, "cursor line should be 5");
        assert_eq!(col, 3, "cursor col should be 3");
    }
}
