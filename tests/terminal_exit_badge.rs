// Marker for mcp-lint: #[cfg(test)]
//! A terminal tab whose program exited shows ● (a Kiro tab: ● exited) and
//! stays open; `terminal.auto-close-on-exit true` closes it instead.

mod fixtures;
mod helpers;

use std::path::Path;
use std::time::{Duration, Instant};

use fixtures::tabs::desktop;
use helpers::{tab_text, temp_project, TestHarness};
use kairn::slots::tab_key;
use kairn::slots::{insert_tab, SlotId};
use txv_core::event::{KeyCode, KeyMod};
use txv_widgets::PtyTerminal;
use txv_widgets::TabLabel;

fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "")]);
    let mut h = TestHarness::with_size(dir.path(), 140, 40);
    h.run_cycles(2);
    (dir, h)
}

/// A tab labelled `label` whose program prints a line and exits.
fn exiting_tab(h: &mut TestHarness, dir: &Path, label: TabLabel) {
    let term =
        PtyTerminal::spawn_command("sh", &["-c", "echo bye"], dir, 80, 24).unwrap_or_else(|e| panic!("spawn: {e}"));
    insert_tab(desktop(h), SlotId::Tools, label, Box::new(term));
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
}

/// Run cycles until `done` holds (or 10 s pass).
fn wait(h: &mut TestHarness, done: impl Fn(&mut TestHarness) -> bool) {
    let start = Instant::now();
    while !done(h) && start.elapsed() < Duration::from_secs(10) {
        h.run_cycles(1);
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn tab_line(h: &TestHarness, title: &str) -> String {
    h.screen_text()
        .lines()
        .find(|l| l.contains(title))
        .unwrap_or_default()
        .to_string()
}

fn has_tab(h: &mut TestHarness, title: &str) -> bool {
    desktop(h)
        .panel(SlotId::Tools as usize)
        .is_some_and(|p| (0..p.tab_count()).any(|i| p.tab_label(i).map(tab_key).as_deref() == Some(title)))
}

#[test]
fn an_exited_terminal_shows_the_dot_and_stays() {
    let (dir, mut h) = harness();
    exiting_tab(&mut h, dir.path(), TabLabel::new("Build"));
    wait(&mut h, |h| tab_line(h, "Build").contains('●'));
    assert!(tab_line(&h, "Build").contains('●'), "tab: {:?}", tab_line(&h, "Build"));
    h.run_cycles(5);
    assert!(has_tab(&mut h, "Build"), "not closed: auto-close is off by default");
}

#[test]
fn an_exited_kiro_tab_says_exited() {
    let (dir, mut h) = harness();
    exiting_tab(&mut h, dir.path(), TabLabel::named("Kiro", "gone"));
    wait(&mut h, |h| {
        tab_line(h, &tab_text(&["Kiro", "gone"])).contains("exited ●")
    });
    assert!(
        tab_line(&h, &tab_text(&["Kiro", "gone"])).contains("exited ●"),
        "tab: {:?}",
        tab_line(&h, &tab_text(&["Kiro", "gone"]))
    );
}

#[test]
fn auto_close_closes_it_and_keeps_a_kiro_session_reopenable() {
    let (dir, mut h) = harness();
    h.state.settings_mut().set_terminal_auto_close(true);
    h.state.kiro_registry_mut().open("gone", Some("sess_g"), None, None);
    exiting_tab(&mut h, dir.path(), TabLabel::named("Kiro", "gone"));
    wait(&mut h, |h| !has_tab(h, "Kiro:gone"));
    assert!(!has_tab(&mut h, "Kiro:gone"), "closed on exit");
    let entry = h
        .state
        .kiro_registry()
        .entry("gone")
        .map(|e| (e.is_open(), e.session_id().map(str::to_string)));
    assert_eq!(
        entry,
        Some((false, Some("sess_g".to_string()))),
        "closed the normal way: reopenable by name"
    );
}
