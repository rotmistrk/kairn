//! MCP LspFormat — verifies no crash when LSP is not running.

mod helpers;

use helpers::{temp_project, TestHarness};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use txv_core::run::Waker;

#[test]
fn lsp_format_no_crash_without_lsp() {
    let dir = temp_project(&[("main.rs", "fn main() {}\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    // Open file first
    h.exec_mcp(McpAction::OpenFile {
        path: "main.rs".to_string(),
    })
    .unwrap();
    h.run_cycles(2);

    // Dispatch LspFormat — LSP not running so should just dispatch command without panic
    let result = h.exec_mcp(McpAction::LspFormat {
        name: "main.rs".to_string(),
    });
    assert!(result.is_ok(), "LspFormat should succeed (just dispatches command)");
    assert_eq!(result.unwrap()["triggered"], "format");
}
