// Marker for mcp-lint: #[cfg(test)]
//! Restored Kiro tabs start Kiro when they are used, check that Kiro still has
//! their session, and wait for a session that is still open elsewhere.

mod fixtures;
mod helpers;

use std::time::Duration;

use fixtures::tabs::desktop;
use helpers::{temp_project, TestHarness};
use kairn::kiro_session_list::KiroSessionList;
use kairn::slots::tab_key;
use kairn::slots::{focus_tab, insert_tab, SlotId};
use kairn::views::kiro_dormant::KiroDormantView;
use txv_core::event::{KeyCode, KeyMod};
use txv_widgets::PtyTerminal;
use txv_widgets::TabLabel;

/// A harness with two restored Kiro tabs: review (session sess_r) and notes (none).
fn restored() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "")]);
    let mut h = TestHarness::new(dir.path());
    h.run_cycles(2);
    let registry = h.state.kiro_registry_mut();
    registry.open("review", Some("sess_r"), None, Some("kairn"));
    registry.open("notes", None, None, None);
    let snapshot = kairn::kiro_registry::KiroTabRegistry::from_state(&registry.to_state(), &[]);
    kairn::session::restore_kiro_tabs(desktop(&mut h), &snapshot);
    h.run_cycles(2);
    (dir, h)
}

fn is_dormant(h: &mut TestHarness, title: &str) -> bool {
    let Some(panel) = desktop(h).panel_mut(SlotId::Tools as usize) else {
        return false;
    };
    let Some(idx) = (0..panel.tab_count()).find(|&i| panel.tab_label(i).map(tab_key).as_deref() == Some(title)) else {
        return false;
    };
    panel
        .view_at_mut(idx)
        .and_then(|v| v.as_any_mut())
        .is_some_and(|a| a.downcast_ref::<KiroDormantView>().is_some())
}

fn messages(h: &TestHarness) -> Vec<String> {
    h.state
        .messages()
        .lock()
        .map(|ring| ring.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default()
}

fn use_tab(h: &mut TestHarness, label: &TabLabel) {
    focus_tab(desktop(h), SlotId::Tools, label);
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    h.inject_key(KeyCode::Char('x'), KeyMod::default());
    h.run_cycles(4);
}

#[test]
fn restored_tabs_wait_as_placeholders_and_say_what_they_resume() {
    let (_dir, mut h) = restored();
    assert!(is_dormant(&mut h, "Kiro:review") && is_dormant(&mut h, "Kiro:notes"));
    use_tab(&mut h, &TabLabel::named("Kiro", "review"));
    let screen = h.screen_text();
    assert!(
        screen.contains("resumes session sess_r (agent kairn)"),
        "screen:\n{screen}"
    );
    assert!(
        screen.contains("Kiro starts when you use this tab."),
        "screen:\n{screen}"
    );
    assert!(
        is_dormant(&mut h, "Kiro:review"),
        "used, but the session list is not in yet: it waits"
    );
}

#[test]
fn using_a_placeholder_starts_kiro_in_it() {
    let (_dir, mut h) = restored();
    h.state
        .kiro_restore_mut()
        .set_list(KiroSessionList::with_ids(&["sess_r"]));
    use_tab(&mut h, &TabLabel::named("Kiro", "review"));
    assert!(!is_dormant(&mut h, "Kiro:review"), "Kiro runs in the tab now");
    assert!(is_dormant(&mut h, "Kiro:notes"), "the other tab still waits");
    let tab = h
        .state
        .kiro_registry()
        .tab_id_of(&TabLabel::named("Kiro", "review"))
        .unwrap_or_default()
        .to_string();
    assert_eq!(h.state.kiro_registry().session_of(&tab), Some("sess_r"));
}

#[test]
fn a_session_kiro_no_longer_has_starts_fresh_and_says_so() {
    let (_dir, mut h) = restored();
    h.state
        .kiro_restore_mut()
        .set_list(KiroSessionList::with_ids(&["something-else"]));
    use_tab(&mut h, &TabLabel::named("Kiro", "review"));
    assert!(!is_dormant(&mut h, "Kiro:review"));
    let tab = h
        .state
        .kiro_registry()
        .tab_id_of(&TabLabel::named("Kiro", "review"))
        .unwrap_or_default()
        .to_string();
    assert_eq!(
        h.state.kiro_registry().session_of(&tab),
        None,
        "the dead session is forgotten"
    );
    let ring = messages(&h);
    assert!(
        ring.iter().any(|m| m.contains("no session sess_r any more")),
        "ring: {ring:#?}"
    );
}

#[test]
fn without_lazy_restore_every_tab_starts_at_once() {
    let (dir, mut h) = restored();
    h.state.settings_mut().kiro_mut().set_lazy_restore(false);
    kairn::startup::start_kiro_restore(&mut h.state);
    h.state
        .kiro_restore_mut()
        .set_list(KiroSessionList::with_ids(&["sess_r"]));
    h.run_cycles(4);
    assert!(!is_dormant(&mut h, "Kiro:review") && !is_dormant(&mut h, "Kiro:notes"));
}

#[test]
fn a_session_busy_elsewhere_goes_back_to_a_placeholder_and_is_tried_again() {
    let dir = temp_project(&[("README.md", "")]);
    let mut h = TestHarness::new(dir.path());
    h.run_cycles(2);
    h.state
        .kiro_registry_mut()
        .open("busy", Some("sess_b"), None, Some("kairn"));
    let script = "echo 'Failed to start session: Session is active in another process (PID 4242)'; exit 1";
    let term =
        PtyTerminal::spawn_command("sh", &["-c", script], dir.path(), 80, 24).unwrap_or_else(|e| panic!("spawn: {e}"));
    insert_tab(
        desktop(&mut h),
        SlotId::Tools,
        TabLabel::named("Kiro", "busy"),
        Box::new(term),
    );
    h.state
        .kiro_restore_mut()
        .set_list(KiroSessionList::with_ids(&["sess_b"]));
    h.state.kiro_restore_mut().watch(&TabLabel::named("Kiro", "busy"), 1);
    for _ in 0..100 {
        h.run_cycles(1);
        std::thread::sleep(Duration::from_millis(20));
        if is_dormant(&mut h, "Kiro:busy") {
            break;
        }
    }
    assert!(is_dormant(&mut h, "Kiro:busy"), "back to a placeholder");
    focus_tab(desktop(&mut h), SlotId::Tools, &TabLabel::named("Kiro", "busy"));
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    assert!(
        h.screen_text().contains("trying again (2 of 5)"),
        "screen:\n{}",
        h.screen_text()
    );
}
