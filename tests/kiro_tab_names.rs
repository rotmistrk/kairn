// Marker for mcp-lint: #[cfg(test)]
//! Kiro tabs have a name you choose (`M-x kiro --name review`), a stable id and a
//! session. All of it is saved as it changes and comes back after a restart.

mod fixtures;
mod helpers;

use fixtures::tabs::desktop;
use helpers::{temp_project, TestHarness};
use kairn::commands::CM_EXECUTE_COMMAND;
use kairn::kiro_registry::KiroTabRegistry;
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use kairn::session;
use kairn::slots::tab_key;
use kairn::slots::SlotId;
use txv_core::event::{KeyCode, KeyMod};
use txv_core::run::Waker;
use txv_widgets::TabLabel;

fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "# names\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    h.run_cycles(2);
    (dir, h)
}

fn run(h: &mut TestHarness, command: &str) {
    h.dispatch_command(CM_EXECUTE_COMMAND, Some(Box::new(command.to_string())));
    h.run_cycles(3);
}

/// Titles of the Kiro tabs in the tools panel (it also holds a shell and Problems).
fn tools_titles(h: &mut TestHarness) -> Vec<String> {
    let Some(panel) = desktop(h).panel(SlotId::Tools as usize) else {
        return Vec::new();
    };
    (0..panel.tab_count())
        .filter_map(|i| panel.tab_label(i).map(tab_key))
        .filter(|t| t.starts_with("Kiro"))
        .collect()
}

fn messages(h: &TestHarness) -> Vec<String> {
    h.state
        .messages()
        .lock()
        .map(|ring| ring.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default()
}

fn state_file(dir: &std::path::Path) -> String {
    std::fs::read_to_string(dir.join(".kairn.state")).unwrap_or_default()
}

/// The saved Kiro tabs: name -> entry.
fn saved_tabs(dir: &std::path::Path) -> serde_json::Value {
    let v: serde_json::Value = serde_json::from_str(&state_file(dir)).unwrap_or_default();
    v["kiro_tabs"].clone()
}

#[test]
fn a_named_tab_is_titled_kiro_colon_name_and_has_an_id() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --name=review");
    assert_eq!(tools_titles(&mut h), ["Kiro:review"]);
    assert!(h
        .state
        .kiro_registry()
        .tab_id_of(&TabLabel::named("Kiro", "review"))
        .is_some());
}

#[test]
fn the_name_is_not_passed_on_and_the_spaced_form_works() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --name notes --agent=kairn");
    assert_eq!(tools_titles(&mut h), ["Kiro:notes"]);
}

#[test]
fn an_open_name_is_focused_not_opened_twice() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --name=review");
    run(&mut h, "kiro --name=other");
    run(&mut h, "kiro --name=review");
    assert_eq!(tools_titles(&mut h), ["Kiro:review", "Kiro:other"]);
    let active = desktop(&mut h)
        .panel(SlotId::Tools as usize)
        .and_then(|p| p.active_label().map(tab_key));
    assert_eq!(active.as_deref(), Some("Kiro:review"));
    assert!(messages(&h).iter().any(|m| m.contains("Kiro:review is already open")));
}

#[test]
fn new_on_an_open_name_is_refused() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --name=review");
    run(&mut h, "kiro --name=review --new");
    assert_eq!(tools_titles(&mut h), ["Kiro:review"]);
    assert!(messages(&h).iter().any(|m| m.contains("close it to start it fresh")));
}

#[test]
fn a_name_is_cleaned_up_and_the_result_is_shown() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --name=a:b");
    assert_eq!(tools_titles(&mut h), ["Kiro:a-b"]);
    assert!(
        messages(&h).iter().any(|m| m.contains("tab name: a-b")),
        "ring: {:#?}",
        messages(&h)
    );
}

#[test]
fn an_unusable_name_opens_nothing_and_says_why() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --name");
    run(&mut h, "kiro --name=!!!");
    assert!(tools_titles(&mut h).is_empty());
    let ring = messages(&h);
    assert!(ring.iter().any(|m| m.contains("needs a value")), "ring: {ring:#?}");
    assert!(
        ring.iter().any(|m| m.contains("not a usable tab name")),
        "ring: {ring:#?}"
    );
}

#[test]
fn unnamed_tabs_keep_their_numbered_titles() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro");
    run(&mut h, "kiro --name=x");
    assert_eq!(tools_titles(&mut h), ["Kiro:0", "Kiro:x"]);
}

#[test]
fn opening_a_tab_saves_it_without_waiting_for_exit() {
    let (dir, mut h) = harness();
    run(&mut h, "kiro --name=review");
    let tabs = saved_tabs(dir.path());
    assert_eq!(tabs["review"]["state"], "open", "saved: {tabs}");
    assert!(tabs["review"]["tab_id"].is_string(), "saved: {tabs}");
    assert_eq!(tabs["review"]["agent"], "kairn", "saved: {tabs}");
}

#[test]
fn a_rename_keeps_the_tab_and_is_saved() {
    let (dir, mut h) = harness();
    run(&mut h, "kiro --name=review");
    let id = h
        .state
        .kiro_registry()
        .tab_id_of(&TabLabel::named("Kiro", "review"))
        .map(str::to_string);
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    run(&mut h, "tab-rename audit");
    assert_eq!(tools_titles(&mut h), ["Kiro:audit"]);
    assert_eq!(
        h.state
            .kiro_registry()
            .tab_id_of(&TabLabel::named("Kiro", "audit"))
            .map(str::to_string),
        id
    );
    let tabs = saved_tabs(dir.path());
    assert!(
        tabs.get("audit").is_some() && tabs.get("review").is_none(),
        "saved: {tabs}"
    );
}

#[test]
fn a_session_id_from_the_hook_is_saved_with_the_tab() {
    let (dir, mut h) = harness();
    run(&mut h, "kiro --name=review");
    let tab = h
        .state
        .kiro_registry()
        .tab_id_of(&TabLabel::named("Kiro", "review"))
        .map(str::to_string)
        .unwrap_or_default();
    let reply = h
        .exec_mcp(McpAction::AgentEvent {
            tab,
            session_id: "sess_42".into(),
            event: "UserPromptSubmit".into(),
            detail: String::new(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reply["changed"], true);
    assert!(state_file(dir.path()).contains("sess_42"));
}

#[test]
fn closing_a_kiro_tab_forgets_it_and_saves() {
    let (dir, mut h) = harness();
    run(&mut h, "kiro --name=review");
    run(&mut h, "kiro --name=other");
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    // The newest tab (Kiro:other) is the active one in the tools panel.
    h.dispatch_command(kairn::commands::CM_TAB_CLOSE, None);
    h.run_cycles(4);
    assert_eq!(tools_titles(&mut h), ["Kiro:review"]);
    assert!(!h.state.kiro_registry().contains(&TabLabel::named("Kiro", "other")));
    let tabs = saved_tabs(dir.path());
    assert!(tabs.get("review").is_some(), "saved: {tabs}");
    assert!(tabs.get("other").is_none(), "no session, nothing to reopen: {tabs}");
}

#[test]
fn after_a_restart_the_tabs_come_back_with_names_ids_sessions_and_agents() {
    let (dir, mut h) = harness();
    run(&mut h, "kiro --name=review");
    run(&mut h, "kiro --name=notes");
    let review = h
        .state
        .kiro_registry()
        .tab_id_of(&TabLabel::named("Kiro", "review"))
        .map(str::to_string);
    let notes = h
        .state
        .kiro_registry()
        .tab_id_of(&TabLabel::named("Kiro", "notes"))
        .map(str::to_string);
    let tab = review.clone().unwrap_or_default();
    h.exec_mcp(McpAction::AgentEvent {
        tab,
        session_id: "sess_7".into(),
        event: "UserPromptSubmit".into(),
        detail: String::new(),
    })
    .unwrap_or_else(|e| panic!("{e}"));
    drop(h);

    let saved = session::load_session(dir.path()).unwrap_or_else(|| panic!("no saved state"));
    let mut fresh = TestHarness::new(dir.path());
    let registry = KiroTabRegistry::from_state(saved.kiro_tabs(), saved.kiro_sessions());
    session::restore_kiro_tabs(desktop(&mut fresh), &registry);
    assert_eq!(tools_titles(&mut fresh), ["Kiro:review", "Kiro:notes"]);
    assert_eq!(
        registry
            .tab_id_of(&TabLabel::named("Kiro", "review"))
            .map(str::to_string),
        review
    );
    assert_eq!(
        registry
            .tab_id_of(&TabLabel::named("Kiro", "notes"))
            .map(str::to_string),
        notes
    );
    assert_eq!(registry.session_of(&review.unwrap_or_default()), Some("sess_7"));
    assert_eq!(registry.session_of(&notes.clone().unwrap_or_default()), None);
    assert_eq!(registry.agent_of(&notes.unwrap_or_default()), Some("kairn"));
}
