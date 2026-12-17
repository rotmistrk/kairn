// Marker for mcp-lint: #[cfg(test)]
//! Closed Kiro tabs are kept by name and can be reopened: `M-x kiro --name X`
//! resumes X's conversation, `--new` starts fresh, plain `M-x kiro` takes the
//! smallest free number, completion offers the closed names.

mod fixtures;
mod helpers;

use std::path::Path;

use fixtures::tabs::desktop;
use helpers::{temp_project, TestHarness};
use kairn::commands::{CM_EXECUTE_COMMAND, CM_TAB_CLOSE};
use kairn::completer::{new_command_list, AppCompleter};
use kairn::kiro_registry::KiroTabRegistry;
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use kairn::session;
use kairn::slots::{focus_tab_by_title, SlotId};
use txv_core::complete::Completer;
use txv_core::event::{KeyCode, KeyMod};
use txv_core::run::Waker;

fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "# history\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    h.run_cycles(2);
    (dir, h)
}

fn run(h: &mut TestHarness, command: &str) {
    h.dispatch_command(CM_EXECUTE_COMMAND, Some(Box::new(command.to_string())));
    h.run_cycles(3);
}

fn titles(h: &mut TestHarness, prefix: &str) -> Vec<String> {
    let Some(panel) = desktop(h).panel(SlotId::Tools as usize) else {
        return Vec::new();
    };
    (0..panel.tab_count())
        .filter_map(|i| panel.tab_title(i).map(str::to_string))
        .filter(|t| t.starts_with(prefix))
        .collect()
}

fn messages(h: &TestHarness) -> Vec<String> {
    h.state
        .messages()
        .lock()
        .map(|ring| ring.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default()
}

/// The hook reports `session` for tab `title`.
fn hook_reports(h: &mut TestHarness, title: &str, session: &str) {
    let tab = h
        .state
        .kiro_registry()
        .tab_id_of(title)
        .map(str::to_string)
        .unwrap_or_default();
    h.exec_mcp(McpAction::AgentEvent {
        tab,
        session_id: session.to_string(),
        event: "UserPromptSubmit".to_string(),
        detail: String::new(),
    })
    .unwrap_or_else(|e| panic!("{e}"));
}

fn close_tab(h: &mut TestHarness, title: &str) {
    assert!(focus_tab_by_title(desktop(h), SlotId::Tools, title), "no tab {title}");
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    h.dispatch_command(CM_TAB_CLOSE, None);
    h.run_cycles(4);
}

fn session_of(h: &TestHarness, title: &str) -> Option<String> {
    let registry = h.state.kiro_registry();
    let tab = registry.tab_id_of(title)?;
    registry.session_of(tab).map(str::to_string)
}

fn saved_state(dir: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(dir.join(".kairn.state")).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

#[test]
fn a_closed_tab_is_reopened_by_name_with_its_conversation() {
    let (dir, mut h) = harness();
    run(&mut h, "kiro --name=review");
    hook_reports(&mut h, "Kiro:review", "sess_r");
    close_tab(&mut h, "Kiro:review");
    assert!(titles(&mut h, "Kiro").is_empty());
    assert_eq!(saved_state(dir.path())["kiro_tabs"]["review"]["state"], "closed");
    run(&mut h, "kiro --name=review");
    assert_eq!(titles(&mut h, "Kiro"), ["Kiro:review"]);
    assert_eq!(session_of(&h, "Kiro:review").as_deref(), Some("sess_r"));
    assert!(
        messages(&h).iter().any(|m| m.contains("Resumed: Kiro:review")),
        "{:#?}",
        messages(&h)
    );
}

#[test]
fn new_starts_a_closed_name_fresh() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --name=review");
    hook_reports(&mut h, "Kiro:review", "sess_r");
    close_tab(&mut h, "Kiro:review");
    run(&mut h, "kiro --name=review --new");
    assert_eq!(titles(&mut h, "Kiro"), ["Kiro:review"]);
    assert_eq!(session_of(&h, "Kiro:review"), None);
    assert!(messages(&h).iter().any(|m| m.contains("Started: Kiro:review")));
}

#[test]
fn plain_kiro_takes_the_smallest_free_number_and_keeps_saved_ones() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro");
    run(&mut h, "kiro");
    run(&mut h, "kiro");
    assert_eq!(titles(&mut h, "Kiro"), ["Kiro:0", "Kiro:1", "Kiro:2"]);
    hook_reports(&mut h, "Kiro:0", "sess_0");
    close_tab(&mut h, "Kiro:0");
    close_tab(&mut h, "Kiro:1");
    run(&mut h, "kiro");
    assert_eq!(
        titles(&mut h, "Kiro"),
        ["Kiro:2", "Kiro:1"],
        "0 is saved (has a session), 1 was forgotten (none) and is free again"
    );
}

#[test]
fn shell_tabs_take_the_smallest_free_number_too() {
    let (_dir, mut h) = harness();
    run(&mut h, "shell");
    run(&mut h, "shell");
    assert_eq!(titles(&mut h, "Shell"), ["Shell:0", "Shell:1", "Shell:2"]);
    close_tab(&mut h, "Shell:1");
    run(&mut h, "shell");
    assert_eq!(
        titles(&mut h, "Shell"),
        ["Shell:0", "Shell:2", "Shell:1"],
        "no duplicate, no gap left"
    );
}

#[test]
fn the_history_is_capped_by_kiro_history() {
    let (_dir, mut h) = harness();
    h.state.settings_mut().kiro_mut().set_history(1);
    for name in ["a", "b"] {
        run(&mut h, &format!("kiro --name={name}"));
        hook_reports(&mut h, &format!("Kiro:{name}"), &format!("sess_{name}"));
        close_tab(&mut h, &format!("Kiro:{name}"));
    }
    assert!(h.state.kiro_registry().entry("b").is_some());
    assert!(
        h.state.kiro_registry().entry("a").is_none(),
        "only the newest closed tab is kept"
    );
}

#[test]
fn renaming_onto_a_closed_name_says_it_replaces_it() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --name=old");
    hook_reports(&mut h, "Kiro:old", "sess_old");
    close_tab(&mut h, "Kiro:old");
    run(&mut h, "kiro --name=x");
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    run(&mut h, "tab-rename old");
    assert_eq!(titles(&mut h, "Kiro"), ["Kiro:old"]);
    assert_eq!(session_of(&h, "Kiro:old"), None, "the renamed tab, not the closed one");
    assert!(
        messages(&h).iter().any(|m| m.contains("replaces a closed tab")),
        "{:#?}",
        messages(&h)
    );
}

#[test]
fn renaming_a_kiro_tab_cleans_up_the_name_and_refuses_an_open_one() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --name=a");
    run(&mut h, "kiro --name=b");
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    run(&mut h, "tab-rename a");
    assert_eq!(titles(&mut h, "Kiro"), ["Kiro:a", "Kiro:b"], "b stays b");
    assert!(messages(&h).iter().any(|m| m.contains("Kiro:a is already open")));
    run(&mut h, "tab-rename my review!");
    assert_eq!(titles(&mut h, "Kiro"), ["Kiro:a", "Kiro:my-review"]);
}

fn complete(names: &KiroTabRegistry, input: &str) -> Vec<(String, String)> {
    let mut c = AppCompleter::new(std::env::temp_dir(), new_command_list());
    c.set_kiro_names(names.named_tabs());
    let mut out = Vec::new();
    let _ = c.complete(input, input.len(), &mut |e| {
        out.push((e.text().to_string(), e.display().to_string()));
        Ok(true)
    });
    out
}

#[test]
fn name_completion_offers_closed_tabs_newest_first_and_fuzzy() {
    let (_dir, mut h) = harness();
    for name in ["review-api", "notes", "still-open"] {
        run(&mut h, &format!("kiro --name={name}"));
        hook_reports(&mut h, &format!("Kiro:{name}"), &format!("sess_{name}"));
    }
    close_tab(&mut h, "Kiro:review-api");
    close_tab(&mut h, "Kiro:notes");
    let registry = h.state.kiro_registry();
    let all: Vec<String> = complete(registry, "kiro --name=").into_iter().map(|(t, _)| t).collect();
    assert_eq!(all.len(), 2, "open tabs are not offered: {all:?}");
    assert!(all.iter().all(|t| t.starts_with("kiro --name=")), "{all:?}");
    let fuzzy = complete(registry, "kiro --name=rvap");
    assert_eq!(fuzzy.len(), 1, "{fuzzy:?}");
    assert_eq!(fuzzy[0].0, "kiro --name=review-api");
    assert!(
        fuzzy[0].1.contains("kairn") && fuzzy[0].1.contains("just now"),
        "agent and age: {fuzzy:?}"
    );
    let after_agent = complete(registry, "kiro --agent=x --name=no");
    assert_eq!(
        after_agent.first().map(|(t, _)| t.as_str()),
        Some("kiro --agent=x --name=notes")
    );
}

#[test]
fn an_old_state_file_keeps_its_tabs() {
    let dir = temp_project(&[("README.md", "")]);
    let old = r#"{"version":4,"layout":"auto","active_tab":0,"editor_tabs":[],"unfolded_dirs":[],
        "kiro_sessions":[{"name":"Kiro:review","session_id":"sess_1"},{"name":"Kiro:0","session_id":null}]}"#;
    std::fs::write(dir.path().join(".kairn.state"), old).unwrap_or_else(|e| panic!("{e}"));
    let saved = session::load_session(dir.path()).unwrap_or_else(|| panic!("the old file must load"));
    let registry = KiroTabRegistry::from_state(saved.kiro_tabs(), saved.kiro_sessions());
    let mut open = Vec::new();
    registry.visit_open(&mut |name, _| open.push(name.to_string()));
    assert_eq!(open, ["review", "0"]);
    let tab = registry.tab_id_of("Kiro:review").unwrap_or_default();
    assert_eq!(registry.session_of(tab), Some("sess_1"));
}
