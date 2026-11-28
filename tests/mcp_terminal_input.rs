//! MCP SendTerminalInput — verifies no crash when sending input to terminal.

mod helpers;

use helpers::{temp_project, TestHarness};
use kairn::commands::CM_NEW_SHELL;
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use txv_core::run::Waker;

#[test]
fn send_terminal_input_no_crash() {
    let dir = temp_project(&[("main.rs", "fn main() {}\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    // Open a shell tab
    h.dispatch_command(CM_NEW_SHELL, None);
    h.run_cycles(3);

    // Send terminal input — may error (PTY not functional in test) but must not panic
    let result = h.exec_mcp(McpAction::SendTerminalInput {
        name: "shell".to_string(),
        input: "echo hi\n".to_string(),
    });
    // Either succeeds or returns an error string — no panic
    assert!(result.is_ok() || result.is_err());
}
