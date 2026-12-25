// Marker for mcp-lint: #[cfg(test)]
//! `M-x kiro --resume-id=` offers every Kiro session of the project; resuming
//! a session a tab already has goes to that tab.

mod fixtures;
mod helpers;

use fixtures::tabs::desktop;
use helpers::{temp_project, TestHarness};
use kairn::commands::{CM_EXECUTE_COMMAND, CM_TAB_CLOSE};
use kairn::completer::{new_command_list, AppCompleter};
use kairn::kiro_registry::KiroTabRegistry;
use kairn::kiro_session_info::KiroSessionInfo;
use kairn::kiro_session_list::KiroSessionList;
use kairn::mcp::commands::McpCommandQueue;
use kairn::slots::tab_key;
use kairn::slots::{focus_tab, SlotId};
use txv_core::complete::Completer;
use txv_core::event::{KeyCode, KeyMod};
use txv_core::run::Waker;
use txv_widgets::TabLabel;

fn sessions() -> KiroSessionList {
    let mut list: Vec<KiroSessionInfo> = (0..40)
        .map(|i| {
            KiroSessionInfo::new(
                &format!("sess_{i:02}"),
                &format!("Old work {i}"),
                &format!("2026-01-{:02}T00:00:00Z", i % 28 + 1),
            )
        })
        .collect();
    list.push(KiroSessionInfo::new(
        "sess_build",
        "Fix the failing build",
        "2026-12-15T18:00:00Z",
    ));
    list.push(KiroSessionInfo::new(
        "sess_docs",
        "Write the README",
        "2026-12-14T09:00:00Z",
    ));
    KiroSessionList::with_sessions(list)
}

fn complete(registry: &KiroTabRegistry, list: &KiroSessionList, input: &str) -> Vec<(String, String)> {
    let mut c = AppCompleter::new(std::env::temp_dir(), new_command_list());
    c.set_kiro_names(registry.named_tabs());
    c.set_kiro_sessions(list.clone());
    let mut out = Vec::new();
    let _ = c.complete(input, input.len(), &mut |e| {
        out.push((e.text().to_string(), e.display().to_string()));
        Ok(true)
    });
    out
}

#[test]
fn all_sessions_newest_first_at_most_thirty() {
    let got = complete(&KiroTabRegistry::default(), &sessions(), "kiro --resume-id=");
    assert_eq!(got.len(), 30, "a project can have hundreds");
    assert_eq!(got[0].0, "kiro --resume-id=sess_build");
    assert_eq!(got[1].0, "kiro --resume-id=sess_docs");
    assert!(
        got[0]
            .1
            .starts_with("Fix the failing build  sess_build…  2026-12-15 18:00"),
        "{:?}",
        got[0]
    );
}

#[test]
fn fuzzy_over_title_and_id() {
    let by_title = complete(&KiroTabRegistry::default(), &sessions(), "kiro --resume-id=readme");
    assert_eq!(
        by_title.first().map(|(t, _)| t.as_str()),
        Some("kiro --resume-id=sess_docs")
    );
    let by_id = complete(&KiroTabRegistry::default(), &sessions(), "kiro --resume-id=sbuild");
    assert_eq!(
        by_id.first().map(|(t, _)| t.as_str()),
        Some("kiro --resume-id=sess_build")
    );
}

#[test]
fn a_session_a_tab_has_shows_the_tab() {
    let mut registry = KiroTabRegistry::default();
    registry.open("review", Some("sess_build"), None, None);
    registry.open("notes", Some("sess_docs"), None, None);
    registry.close(&TabLabel::named("Kiro", "notes"), 50);
    registry.publish_names();
    let got = complete(&registry, &sessions(), "kiro --resume-id=");
    assert!(got[0].1.ends_with("[Kiro:review]"), "{:?}", got[0]);
    assert!(got[1].1.ends_with("[notes, closed]"), "{:?}", got[1]);
    let names: Vec<String> = complete(&registry, &sessions(), "kiro --name=")
        .into_iter()
        .map(|(t, _)| t)
        .collect();
    assert_eq!(names, ["kiro --name=notes"], "--name= still offers closed tabs only");
}

fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    h.run_cycles(2);
    (dir, h)
}

fn run(h: &mut TestHarness, command: &str) {
    h.dispatch_command(CM_EXECUTE_COMMAND, Some(Box::new(command.to_string())));
    h.run_cycles(3);
}

fn kiro_titles(h: &mut TestHarness) -> Vec<String> {
    let Some(panel) = desktop(h).panel(SlotId::Tools as usize) else {
        return Vec::new();
    };
    (0..panel.tab_count())
        .filter_map(|i| panel.tab_label(i))
        .filter(|l| l.is_kind("Kiro"))
        .map(tab_key)
        .collect()
}

#[test]
fn resuming_a_session_that_a_tab_has_open_goes_to_that_tab() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --resume-id=sess_x --name=review");
    run(&mut h, "kiro --name=other");
    run(&mut h, "kiro --resume-id=sess_x");
    assert_eq!(
        kiro_titles(&mut h),
        ["Kiro:review", "Kiro:other"],
        "no second Kiro on the same session"
    );
    let active = desktop(&mut h)
        .panel(SlotId::Tools as usize)
        .and_then(|p| p.active_label().map(tab_key));
    assert_eq!(active.as_deref(), Some("Kiro:review"));
}

#[test]
fn resuming_a_session_of_a_closed_tab_reopens_it_under_its_name() {
    let (_dir, mut h) = harness();
    run(&mut h, "kiro --resume-id=sess_y --name=audit");
    focus_tab(desktop(&mut h), SlotId::Tools, &TabLabel::named("Kiro", "audit"));
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    h.dispatch_command(CM_TAB_CLOSE, None);
    h.run_cycles(4);
    assert!(kiro_titles(&mut h).is_empty());
    run(&mut h, "kiro --resume-id=sess_y");
    assert_eq!(kiro_titles(&mut h), ["Kiro:audit"]);
}
