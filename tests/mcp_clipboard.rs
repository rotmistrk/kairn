//! Test: MCP clipboard_copy, clipboard_paste, clipboard_list tools.

mod helpers;

use helpers::{temp_project, TestHarness};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use txv_core::run::Waker;

#[test]
fn mcp_clipboard_copy_paste_list() {
    let dir = temp_project(&[("a.txt", "")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    h.run_cycles(2);

    // Copy "hello" via MCP
    let result = h.exec_mcp(McpAction::ClipboardCopy {
        text: "hello".to_string(),
        source: "test".to_string(),
    });
    assert!(result.is_ok());

    // List clipboard — should contain "hello"
    let list = h.exec_mcp(McpAction::ClipboardList).unwrap();
    let entries = list["entries"].as_array().unwrap();
    assert!(!entries.is_empty(), "clipboard should have entries");
    assert_eq!(entries[0]["first_line"], "hello");

    // Paste — should return "hello"
    let paste = h.exec_mcp(McpAction::ClipboardPaste).unwrap();
    assert_eq!(paste["text"], "hello");
}
