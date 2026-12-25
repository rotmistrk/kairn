// Marker for mcp-lint: #[cfg(test)]
//! A full tools panel and its oldest tab, a running Kiro tab: `kiro.evict ask`
//! (default) asks first, `kiro.evict close` closes it at once, because it can
//! be reopened by name.

mod fixtures;
mod helpers;

use fixtures::tabs::{desktop, focus_key};
use helpers::{temp_project, TestHarness};
use kairn::commands::CM_EXECUTE_COMMAND;
use kairn::settings::KiroEvict;
use kairn::slots::tab_key;
use kairn::slots::{insert_tab, SlotId};
use txv_core::event::{KeyCode, KeyMod};
use txv_widgets::PtyTerminal;
use txv_widgets::TabLabel;

/// A harness whose tools panel is full and whose least recently used tab is
/// `Kiro:busy`, a real running process with a session.
fn full_panel_with_busy_kiro(evict: KiroEvict) -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "")]);
    let mut h = TestHarness::new(dir.path());
    h.run_cycles(2);
    let term = PtyTerminal::spawn_command("sh", &["-c", "exec cat"], dir.path(), 80, 24)
        .unwrap_or_else(|e| panic!("spawn: {e}"));
    insert_tab(
        desktop(&mut h),
        SlotId::Tools,
        TabLabel::named("Kiro", "busy"),
        Box::new(term),
    );
    h.state
        .kiro_registry_mut()
        .open("busy", Some("sess_busy"), None, Some("kairn"));
    let others: Vec<String> = titles(&mut h).into_iter().filter(|t| t != "Kiro:busy").collect();
    for t in &others {
        focus_key(&mut h, SlotId::Tools, t);
        h.run_cycles(1);
    }
    let count = titles(&mut h).len();
    h.state.settings_mut().set_max_tabs(count as u16);
    h.state.settings_mut().kiro_mut().set_evict(evict);
    (dir, h)
}

fn titles(h: &mut TestHarness) -> Vec<String> {
    let Some(panel) = desktop(h).panel(SlotId::Tools as usize) else {
        return Vec::new();
    };
    (0..panel.tab_count())
        .filter_map(|i| panel.tab_label(i).map(tab_key))
        .collect()
}

fn open_new(h: &mut TestHarness) {
    h.dispatch_command(CM_EXECUTE_COMMAND, Some(Box::new("kiro --name=new".to_string())));
    h.run_cycles(4);
}

#[test]
fn close_evicts_the_oldest_kiro_tab_and_keeps_it_reopenable() {
    let (_dir, mut h) = full_panel_with_busy_kiro(KiroEvict::Close);
    open_new(&mut h);
    let now = titles(&mut h);
    assert!(now.contains(&"Kiro:new".to_string()), "tabs: {now:?}");
    assert!(!now.contains(&"Kiro:busy".to_string()), "tabs: {now:?}");
    let busy = h
        .state
        .kiro_registry()
        .entry("busy")
        .map(|e| (e.is_open(), e.session_id().map(str::to_string)));
    assert_eq!(
        busy,
        Some((false, Some("sess_busy".to_string()))),
        "kept in the history"
    );
}

#[test]
fn ask_asks_and_yes_closes_the_running_tab() {
    let (_dir, mut h) = full_panel_with_busy_kiro(KiroEvict::Ask);
    open_new(&mut h);
    let screen = h.screen_text();
    assert!(
        screen.contains("Panel full: close Kiro:busy (still running)?"),
        "screen:\n{screen}"
    );
    assert!(
        !titles(&mut h).contains(&"Kiro:new".to_string()),
        "waits for the answer"
    );
    h.inject_key(KeyCode::Char('y'), KeyMod::default());
    h.run_cycles(6);
    let now = titles(&mut h);
    assert!(
        now.contains(&"Kiro:new".to_string()) && !now.contains(&"Kiro:busy".to_string()),
        "tabs: {now:?}"
    );
}

#[test]
fn ask_and_no_keeps_the_running_tab_and_says_so() {
    let (_dir, mut h) = full_panel_with_busy_kiro(KiroEvict::Ask);
    open_new(&mut h);
    h.inject_key(KeyCode::Char('n'), KeyMod::default());
    h.run_cycles(6);
    let now = titles(&mut h);
    assert!(
        now.contains(&"Kiro:busy".to_string()) && !now.contains(&"Kiro:new".to_string()),
        "tabs: {now:?}"
    );
    // Nothing stays queued: opening another tab later does not bring Kiro:new along.
    h.state.settings_mut().set_max_tabs(0);
    h.dispatch_command(CM_EXECUTE_COMMAND, Some(Box::new("kiro --name=later".to_string())));
    h.run_cycles(4);
    let later = titles(&mut h);
    assert!(
        later.contains(&"Kiro:later".to_string()) && !later.contains(&"Kiro:new".to_string()),
        "tabs: {later:?}"
    );
    let ring: Vec<String> = h
        .state
        .messages()
        .lock()
        .map(|r| r.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default();
    assert!(
        ring.iter().any(|m| m.contains("Kiro:new not opened")),
        "ring: {ring:#?}"
    );
}

#[test]
fn a_cancelled_eviction_does_not_leave_the_name_stuck_open() {
    let (_dir, mut h) = full_panel_with_busy_kiro(KiroEvict::Ask);
    open_new(&mut h);
    // The prompt is not answered; the panel gets room another way.
    h.state.settings_mut().set_max_tabs(0);
    open_new(&mut h);
    let now = titles(&mut h);
    assert!(
        now.contains(&"Kiro:new".to_string()),
        "opened, not 'already open': {now:?}"
    );
}
