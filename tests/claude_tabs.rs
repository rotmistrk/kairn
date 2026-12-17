// Marker for mcp-lint: #[cfg(test)]
//! Claude Code tabs: `M-x claude`, names, the session id a prompt reports,
//! reopening by name, and the saved state. Same rules as Kiro tabs, `Claude:` titles.

mod fixtures;
mod helpers;

use fixtures::tabs::desktop;
use helpers::{temp_project, TestHarness};
use kairn::commands::{CM_EXECUTE_COMMAND, CM_TAB_CLOSE};
use kairn::completer::{new_command_list, AppCompleter};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use kairn::slots::{focus_tab_by_title, SlotId};
use txv_core::complete::Completer;
use txv_core::event::{KeyCode, KeyMod};
use txv_core::run::Waker;

fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "# claude\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    h.run_cycles(2);
    (dir, h)
}

fn run(h: &mut TestHarness, command: &str) {
    h.dispatch_command(CM_EXECUTE_COMMAND, Some(Box::new(command.to_string())));
    h.run_cycles(3);
}

fn claude_titles(h: &mut TestHarness) -> Vec<String> {
    let Some(panel) = desktop(h).panel(SlotId::Tools as usize) else {
        return Vec::new();
    };
    (0..panel.tab_count())
        .filter_map(|i| panel.tab_title(i).map(str::to_string))
        .filter(|t| t.starts_with("Claude"))
        .collect()
}

fn messages(h: &TestHarness) -> Vec<String> {
    h.state
        .messages()
        .lock()
        .map(|ring| ring.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default()
}

fn event(h: &mut TestHarness, title: &str, session: &str, name: &str) -> serde_json::Value {
    let tab = h
        .state
        .claude_registry()
        .tab_id_of(title)
        .unwrap_or_default()
        .to_string();
    h.exec_mcp(McpAction::AgentEvent {
        tab,
        session_id: session.to_string(),
        event: name.to_string(),
        detail: String::new(),
    })
    .unwrap_or_else(|e| panic!("{e}"))
}

fn close_tab(h: &mut TestHarness, title: &str) {
    assert!(focus_tab_by_title(desktop(h), SlotId::Tools, title), "no tab {title}");
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    h.dispatch_command(CM_TAB_CLOSE, None);
    h.run_cycles(4);
}

fn saved(dir: &std::path::Path) -> serde_json::Value {
    let text = std::fs::read_to_string(dir.join(".kairn.state")).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

#[test]
fn claude_opens_numbered_tabs() {
    let (_dir, mut h) = harness();
    run(&mut h, "claude");
    run(&mut h, "claude");
    assert_eq!(claude_titles(&mut h), ["Claude:0", "Claude:1"]);
    assert!(
        h.state.kiro_registry().next_number() == "0",
        "Kiro numbering is separate"
    );
}

#[test]
fn a_named_tab_is_focused_when_asked_for_again() {
    let (_dir, mut h) = harness();
    run(&mut h, "claude --name=review");
    run(&mut h, "claude --name=review");
    assert_eq!(claude_titles(&mut h), ["Claude:review"]);
    assert!(messages(&h).iter().any(|m| m.contains("Claude:review is already open")));
}

#[test]
fn a_prompt_binds_the_session_and_it_is_saved() {
    let (dir, mut h) = harness();
    run(&mut h, "claude --name=review");
    let reply = event(&mut h, "Claude:review", "sess-1", "UserPromptSubmit");
    assert_eq!(reply["changed"], true);
    assert_eq!(saved(dir.path())["claude_tabs"]["review"]["session_id"], "sess-1");
    assert!(saved(dir.path())["kiro_tabs"].as_object().is_none_or(|o| o.is_empty()));
}

#[test]
fn other_events_do_not_bind_a_session_that_has_no_prompt_yet() {
    let (_dir, mut h) = harness();
    run(&mut h, "claude --name=review");
    let reply = event(&mut h, "Claude:review", "sess-1", "SessionStart");
    assert_eq!(reply["changed"], false);
    assert_eq!(
        h.state.claude_registry().entry("review").and_then(|e| e.session_id()),
        None
    );
}

#[test]
fn a_closed_tab_is_reopened_with_its_session() {
    let (_dir, mut h) = harness();
    run(&mut h, "claude --name=review");
    event(&mut h, "Claude:review", "sess-1", "UserPromptSubmit");
    close_tab(&mut h, "Claude:review");
    assert!(claude_titles(&mut h).is_empty());
    run(&mut h, "claude --name=review");
    assert!(
        messages(&h).iter().any(|m| m.contains("Resumed: Claude:review")),
        "{:?}",
        messages(&h)
    );
    close_tab(&mut h, "Claude:review");
    run(&mut h, "claude --name=review --new");
    assert!(messages(&h).iter().any(|m| m.contains("Started: Claude:review")));
}

#[test]
fn kiro_and_claude_tabs_with_the_same_name_do_not_clash() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --name=x");
    run(&mut h, "claude --name=x");
    assert_eq!(claude_titles(&mut h), ["Claude:x"]);
    assert!(h.state.kiro_registry().contains("Kiro:x"));
}

#[test]
fn saved_claude_tabs_come_back_as_placeholders() {
    let (dir, mut h) = harness();
    run(&mut h, "claude --name=review");
    event(&mut h, "Claude:review", "sess-1", "UserPromptSubmit");
    drop(h);
    let state = kairn::session::load_session(dir.path()).unwrap_or_else(|| panic!("no saved state"));
    let mut fresh = TestHarness::new(dir.path());
    let mut registry = kairn::agent_kind::AgentKind::Claude.new_registry();
    registry.load(state.claude_tabs(), &[]);
    assert_eq!(
        registry.session_of(registry.tab_id_of("Claude:review").unwrap_or("")),
        Some("sess-1")
    );
    kairn::session::restore_kiro_tabs(desktop(&mut fresh), &registry);
    assert_eq!(claude_titles(&mut fresh), ["Claude:review"]);
    focus_tab_by_title(desktop(&mut fresh), SlotId::Tools, "Claude:review");
    fresh.run_cycles(2);
    assert!(
        fresh.screen_text().contains("resumes session sess-1"),
        "{}",
        fresh.screen_text()
    );
    assert!(fresh.screen_text().contains("Claude starts when you use this tab."));
}

fn complete(h: &TestHarness, input: &str) -> Vec<(String, String)> {
    let mut c = AppCompleter::new(std::env::temp_dir(), new_command_list());
    c.set_claude_names(h.state.claude_registry().named_tabs());
    let mut out = Vec::new();
    let _ = c.complete(input, input.len(), &mut |e| {
        out.push((e.text().to_string(), e.display().to_string()));
        Ok(true)
    });
    out
}

#[test]
fn name_completion_offers_closed_claude_tabs() {
    let (_dir, mut h) = harness();
    for name in ["review-api", "notes", "open-one"] {
        run(&mut h, &format!("claude --name={name}"));
        event(
            &mut h,
            &format!("Claude:{name}"),
            &format!("sess-{name}"),
            "UserPromptSubmit",
        );
    }
    close_tab(&mut h, "Claude:review-api");
    close_tab(&mut h, "Claude:notes");
    let all = complete(&h, "claude --name=");
    assert_eq!(all.len(), 2, "open tabs are not offered: {all:?}");
    assert!(all.iter().all(|(t, _)| t.starts_with("claude --name=")), "{all:?}");
    let fuzzy = complete(&h, "claude --name=rvap");
    assert_eq!(fuzzy.len(), 1, "{fuzzy:?}");
    assert_eq!(fuzzy[0].0, "claude --name=review-api");
    assert!(fuzzy[0].1.contains("just now"), "{fuzzy:?}");
    let options: Vec<String> = complete(&h, "claude --n").into_iter().map(|(t, _)| t).collect();
    assert_eq!(options, ["claude --name=", "claude --new"]);
}

#[test]
fn renaming_a_claude_tab_keeps_its_entry() {
    let (_dir, mut h) = harness();
    run(&mut h, "claude --name=a");
    event(&mut h, "Claude:a", "sess-1", "UserPromptSubmit");
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    run(&mut h, "tab-rename my review!");
    assert_eq!(claude_titles(&mut h), ["Claude:my-review"]);
    assert!(h.state.claude_registry().contains("Claude:my-review"));
    let tab = h
        .state
        .claude_registry()
        .tab_id_of("Claude:my-review")
        .unwrap_or("")
        .to_string();
    assert_eq!(h.state.claude_registry().session_of(&tab), Some("sess-1"));
}

#[test]
fn opening_and_closing_a_tab_is_saved_without_waiting_for_a_prompt() {
    let (dir, mut h) = harness();
    run(&mut h, "claude --name=quick");
    h.run_cycles(2);
    assert_eq!(saved(dir.path())["claude_tabs"]["quick"]["state"], "open");
    event(&mut h, "Claude:quick", "sess-q", "UserPromptSubmit");
    close_tab(&mut h, "Claude:quick");
    h.run_cycles(2);
    assert_eq!(saved(dir.path())["claude_tabs"]["quick"]["state"], "closed");
}
