// Marker for mcp-lint: #[cfg(test)]
//! A Claude Code tab shows its state from the hook events it reports:
//! working while a prompt or tool runs, waiting at a permission prompt, done after a turn.

mod fixtures;
mod helpers;

use fixtures::tabs::desktop;
use helpers::{temp_project, TestHarness};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use kairn::slots::tab_key;
use kairn::slots::{insert_tab, SlotId};
use txv_core::run::Waker;
use txv_widgets::pty_signals::SignalBadge;
use txv_widgets::PtyTerminal;
use txv_widgets::TabLabel;

const TITLE: &str = "Claude:a";

fn harness() -> (tempfile::TempDir, TestHarness, String) {
    let dir = temp_project(&[("README.md", "x\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    let term = PtyTerminal::spawn_command("sh", &["-c", "exec cat"], dir.path(), 80, 24)
        .unwrap_or_else(|e| panic!("spawn: {e}"));
    let label = TabLabel::named("Claude", "a");
    insert_tab(desktop(&mut h), SlotId::Tools, label.clone(), Box::new(term));
    let tab = h.state.claude_registry_mut().register(&label);
    h.run_cycles(2);
    (dir, h, tab)
}

fn send(h: &mut TestHarness, tab: &str, event: &str, detail: &str) {
    h.exec_mcp(McpAction::AgentEvent {
        tab: tab.to_string(),
        session_id: "sess-1".to_string(),
        event: event.to_string(),
        detail: detail.to_string(),
    })
    .unwrap_or_else(|e| panic!("{e}"));
}

fn badge(h: &mut TestHarness) -> (Option<SignalBadge>, Option<String>) {
    let panel = desktop(h).panel_mut(SlotId::Tools as usize);
    let pty = panel
        .and_then(|p| {
            (0..p.tab_count())
                .find(|&i| p.tab_label(i).map(tab_key).as_deref() == Some(TITLE))
                .map(|i| (p, i))
        })
        .and_then(|(p, i)| p.view_at_mut(i))
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_mut::<PtyTerminal>());
    match pty {
        Some(t) => (t.signal_badge(), t.agent_activity().map(str::to_string)),
        None => (None, None),
    }
}

#[test]
fn a_prompt_makes_the_tab_work_and_the_end_of_the_turn_finishes_it() {
    let (_dir, mut h, tab) = harness();
    assert_eq!(badge(&mut h).0, None, "no signal yet");
    send(&mut h, &tab, "UserPromptSubmit", "");
    assert_eq!(badge(&mut h).0, Some(SignalBadge::Working(None)));
    send(&mut h, &tab, "Stop", "");
    let (state, activity) = badge(&mut h);
    assert!(
        matches!(state, Some(SignalBadge::Unread | SignalBadge::Idle)),
        "{state:?}"
    );
    assert_eq!(activity, None);
}

#[test]
fn a_tool_call_shows_what_it_does() {
    let (_dir, mut h, tab) = harness();
    send(&mut h, &tab, "PreToolUse", "Edit src/main.rs");
    assert_eq!(
        badge(&mut h),
        (Some(SignalBadge::Working(None)), Some("Edit src/main.rs".to_string()))
    );
}

#[test]
fn a_permission_request_needs_input_until_the_tool_runs() {
    let (_dir, mut h, tab) = harness();
    send(&mut h, &tab, "UserPromptSubmit", "");
    send(&mut h, &tab, "PermissionRequest", "Bash rm -rf x");
    assert_eq!(badge(&mut h).0, Some(SignalBadge::NeedsInput));
    send(&mut h, &tab, "PostToolUse", "");
    assert_eq!(badge(&mut h).0, Some(SignalBadge::Working(None)));
}

#[test]
fn an_event_from_an_unknown_tab_changes_nothing() {
    let (_dir, mut h, _tab) = harness();
    send(&mut h, "no-such-tab", "UserPromptSubmit", "");
    assert_eq!(badge(&mut h).0, None);
}
