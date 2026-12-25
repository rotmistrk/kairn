//! Agent (Kiro, Claude Code) tabs for behavioral tests: a harness that takes
//! MCP calls, M-x commands, hook events, closing a tab, the message ring.
#![allow(dead_code)]

use kairn::agent_kind::AgentKind;
use kairn::commands::{CM_EXECUTE_COMMAND, CM_TAB_CLOSE};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use kairn::slots::{focus_tab, SlotId};
use txv_core::event::{KeyCode, KeyMod};
use txv_core::run::Waker;
use txv_widgets::TabLabel;

use crate::fixtures::tabs::desktop;
use crate::helpers::{temp_project, TestHarness};

/// A project with a README whose harness takes MCP calls.
pub fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "# agents\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    h.run_cycles(2);
    (dir, h)
}

/// Run an M-x command.
pub fn run(h: &mut TestHarness, command: &str) {
    h.dispatch_command(CM_EXECUTE_COMMAND, Some(Box::new(command.to_string())));
    h.run_cycles(3);
}

/// Every message in the ring.
pub fn messages(h: &TestHarness) -> Vec<String> {
    h.state
        .messages()
        .lock()
        .map(|ring| ring.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default()
}

/// The hook of agent tab `label` reports event `name` with `session`.
pub fn agent_event(
    h: &mut TestHarness,
    kind: AgentKind,
    label: &TabLabel,
    session: &str,
    name: &str,
) -> serde_json::Value {
    let tab = h.state.registry(kind).tab_id_of(label).unwrap_or_default().to_string();
    h.exec_mcp(McpAction::AgentEvent {
        tab,
        session_id: session.to_string(),
        event: name.to_string(),
        detail: String::new(),
    })
    .unwrap_or_else(|e| panic!("{e}"))
}

/// Close tool tab `label` the way the user does (focus it, close it).
pub fn close_tab(h: &mut TestHarness, label: &TabLabel) {
    assert!(focus_tab(desktop(h), SlotId::Tools, label), "no tab {label:?}");
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    h.dispatch_command(CM_TAB_CLOSE, None);
    h.run_cycles(4);
}
