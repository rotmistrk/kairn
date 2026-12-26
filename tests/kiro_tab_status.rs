// Marker for mcp-lint: #[cfg(test)]
//! A Kiro tab's title shows its state as a word: `Kiro:review ◐ working`.

mod fixtures;
mod helpers;

use std::path::Path;
use std::time::{Duration, Instant};

use fixtures::tabs::desktop;
use helpers::{tab_text, temp_project, TestHarness};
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

/// A tab labelled `label` whose program reports Kiro state `kiro_state` and stays.
fn tab_reporting(h: &mut TestHarness, dir: &Path, label: TabLabel, kiro_state: &str) {
    let script = format!("printf '\\033]7501;state={kiro_state}:app=kiro-cli\\007'; exec cat");
    let term = PtyTerminal::spawn_command("sh", &["-c", &script], dir, 80, 24).unwrap_or_else(|e| panic!("spawn: {e}"));
    insert_tab(desktop(h), SlotId::Tools, label, Box::new(term));
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
}

fn wait_for_line(h: &mut TestHarness, title: &str, text: &str) -> String {
    wait_until_line(h, title, |line| line.contains(text))
}

/// The screen line with `title`, once `done` holds for it (or after 10 s).
fn wait_until_line(h: &mut TestHarness, title: &str, done: impl Fn(&str) -> bool) -> String {
    let start = Instant::now();
    loop {
        h.run_cycles(1);
        let line = h
            .screen_text()
            .lines()
            .find(|l| l.contains(title))
            .unwrap_or_default()
            .to_string();
        if done(&line) || start.elapsed() > Duration::from_secs(10) {
            return line;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_working_kiro_tab_says_working() {
    let (dir, mut h) = harness();
    tab_reporting(&mut h, dir.path(), TabLabel::named("Kiro", "review"), "working");
    let line = wait_for_line(&mut h, &tab_text(&["Kiro", "review"]), "working");
    assert!(line.contains("working"), "tab line: {line:?}");
}

#[test]
fn a_waiting_kiro_tab_says_waiting() {
    let (dir, mut h) = harness();
    tab_reporting(
        &mut h,
        dir.path(),
        TabLabel::named("Kiro", "review"),
        "blocked:kind=permission",
    );
    let line = wait_for_line(&mut h, &tab_text(&["Kiro", "review"]), "waiting");
    assert!(line.contains('⏸') && line.contains("waiting"), "tab line: {line:?}");
}

#[test]
fn glyph_mode_and_other_tabs_show_no_word() {
    let (dir, mut h) = harness();
    h.state.settings_mut().kiro_mut().set_tab_status_words(false);
    tab_reporting(&mut h, dir.path(), TabLabel::named("Kiro", "quiet"), "working");
    tab_reporting(&mut h, dir.path(), TabLabel::new("Build"), "working");
    let spinning = |line: &str| "◐◑◒◓".chars().any(|c| line.contains(c));
    let kiro = wait_until_line(&mut h, &tab_text(&["Kiro", "quiet"]), spinning);
    let build = wait_until_line(&mut h, "Build", spinning);
    assert!(
        spinning(&kiro) && spinning(&build),
        "both work: kiro {kiro:?} build {build:?}"
    );
    assert!(
        !kiro.contains("working") && !build.contains("working"),
        "kiro: {kiro:?} build: {build:?}"
    );
}

#[test]
fn the_tab_keeps_its_name_beside_the_programs_title_and_ends_with_the_state() {
    let (dir, mut h) = harness();
    let script = "printf '\\033]0;kiro: Read the todo\\007\\033]7501;state=working:app=kiro-cli\\007'; exec cat";
    let term =
        PtyTerminal::spawn_command("sh", &["-c", script], dir.path(), 80, 24).unwrap_or_else(|e| panic!("spawn: {e}"));
    insert_tab(
        desktop(&mut h),
        SlotId::Tools,
        TabLabel::named("Kiro", "feature"),
        Box::new(term),
    );
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    let want = tab_text(&["Kiro", "feature", "kiro: Read the todo", "working"]);
    let with_badge = |line: &str| "◐◑◒◓".chars().any(|c| line.contains(&format!("{want} {c}")));
    let line = wait_until_line(&mut h, &want, with_badge);
    assert!(with_badge(&line), "name, title, state, then the badge: {line:?}");
}

/// The foreground of the first cell of `text` on screen.
fn fg_of(h: &TestHarness, text: &str) -> Option<txv_core::cell::Color> {
    let buf = h.backend.buffer()?;
    let width = text.chars().count();
    (0..buf.height()).find_map(|y| {
        let row: Vec<char> = (0..buf.width()).map(|x| buf.cell(x, y).ch()).collect();
        let col = row.windows(width).position(|w| w.iter().collect::<String>() == text)?;
        Some(buf.cell(u16::try_from(col).ok()?, y).style().fg())
    })
}

#[test]
fn the_state_word_has_the_badges_colour() {
    let (dir, mut h) = harness();
    tab_reporting(
        &mut h,
        dir.path(),
        TabLabel::named("Kiro", "review"),
        "blocked:kind=permission",
    );
    wait_for_line(&mut h, &tab_text(&["Kiro", "review"]), "waiting");
    let (word, badge) = (fg_of(&h, "waiting"), fg_of(&h, "⏸"));
    assert!(word.is_some() && word == badge, "word {word:?} badge {badge:?}");
}
