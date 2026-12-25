// Marker for mcp-lint: #[cfg(test)]
//! kairn tells iTerm2 what its Kiro tabs do: the progress bar, a status
//! variable and, while kairn is not focused, notifications. Focus changes of
//! the outer terminal reach the programs in terminal tabs that asked for them.

mod fixtures;
mod helpers;

use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fixtures::tabs::desktop;
use helpers::{temp_project, TestHarness};
use kairn::iterm_out::ItermOut;
use kairn::slots::tab_key;
use kairn::slots::{insert_tab, SlotId};
use txv_core::commands::CM_FOCUS_CHANGED;
use txv_widgets::PtyTerminal;
use txv_widgets::TabLabel;

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut v) = self.0.lock() {
            v.extend_from_slice(buf);
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn text(&self) -> String {
        self.0
            .lock()
            .map(|v| String::from_utf8_lossy(&v).into_owned())
            .unwrap_or_default()
    }
}

fn harness() -> (tempfile::TempDir, TestHarness, Captured) {
    let dir = temp_project(&[("README.md", "")]);
    let mut h = TestHarness::new(dir.path());
    assert!(!h.state.iterm().is_on(), "tests never write to the real terminal");
    let cap = Captured::default();
    *h.state.iterm_mut() = ItermOut::start(Some(Box::new(cap.clone())), false);
    h.run_cycles(2);
    (dir, h, cap)
}

/// A tab labelled `label` running `script` (which stays alive at the end).
fn tab(h: &mut TestHarness, dir: &Path, label: TabLabel, script: &str) {
    let term = PtyTerminal::spawn_command("sh", &["-c", script], dir, 80, 24).unwrap_or_else(|e| panic!("spawn: {e}"));
    insert_tab(desktop(h), SlotId::Tools, label, Box::new(term));
}

fn wait_for(h: &mut TestHarness, cap: &Captured, text: &str) -> String {
    let start = Instant::now();
    while !cap.text().contains(text) && start.elapsed() < Duration::from_secs(10) {
        h.run_cycles(1);
        std::thread::sleep(Duration::from_millis(20));
    }
    cap.text()
}

fn kiro(state: &str) -> String {
    format!("printf '\\033]7501;state={state}:app=kiro-cli\\007'")
}

#[test]
fn a_working_kiro_tab_shows_the_bar_and_the_status() {
    let (dir, mut h, cap) = harness();
    tab(
        &mut h,
        dir.path(),
        TabLabel::named("Kiro", "a"),
        &format!("{}; exec cat", kiro("working")),
    );
    let out = wait_for(&mut h, &cap, "\x1b]9;4;3\x07");
    assert!(out.contains("\x1b]9;4;3\x07"), "{out:?}");
    assert!(
        out.contains("SetUserVar=kairn_status=MSB3b3JraW5n"),
        "1 working: {out:?}"
    );
}

#[test]
fn a_kiro_tab_waiting_for_approval_turns_the_bar_yellow() {
    let (dir, mut h, cap) = harness();
    let script = format!("{}; {}; exec cat", kiro("working"), kiro("blocked:kind=permission"));
    tab(&mut h, dir.path(), TabLabel::named("Kiro", "a"), &script);
    let out = wait_for(&mut h, &cap, "\x1b]9;4;4\x07");
    assert!(out.contains("\x1b]9;4;4\x07"), "{out:?}");
}

#[test]
fn while_kairn_is_not_focused_a_finished_tab_is_notified() {
    let (dir, mut h, cap) = harness();
    h.dispatch_command(CM_FOCUS_CHANGED, Some(Box::new(false)));
    let script = format!("{}; sleep 0.5; {}; exec cat", kiro("working"), kiro("done"));
    tab(&mut h, dir.path(), TabLabel::named("Kiro", "a"), &script);
    let out = wait_for(&mut h, &cap, "kairn: Kiro:a finished");
    assert!(out.contains("\x1b]9;kairn: Kiro:a finished\x07"), "{out:?}");
}

#[test]
fn shell_tabs_do_not_count() {
    let (dir, mut h, cap) = harness();
    tab(
        &mut h,
        dir.path(),
        TabLabel::new("Build"),
        &format!("{}; exec cat", kiro("working")),
    );
    for _ in 0..30 {
        h.run_cycles(1);
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!cap.text().contains("\x1b]9;4;3"), "{:?}", cap.text());
}

fn pty<'a>(h: &'a mut TestHarness, title: &str) -> &'a mut PtyTerminal {
    let panel = desktop(h)
        .panel_mut(SlotId::Tools as usize)
        .unwrap_or_else(|| panic!("tools panel"));
    let idx = (0..panel.tab_count())
        .find(|&i| panel.tab_label(i).map(tab_key).as_deref() == Some(title))
        .unwrap_or_else(|| panic!("no {title}"));
    panel
        .view_at_mut(idx)
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_mut::<PtyTerminal>())
        .unwrap_or_else(|| panic!("{title} is not a terminal"))
}

#[test]
fn a_focus_change_reaches_a_program_that_asked() {
    let (dir, mut h, _cap) = harness();
    let script = "printf '\\033[?1004h'; read -r line; printf 'GOT[%s]END' \"$line\" | cat -v; exec cat";
    tab(&mut h, dir.path(), TabLabel::named("Kiro", "f"), script);
    // Let the program start and turn focus reporting on.
    for _ in 0..25 {
        h.run_cycles(1);
        std::thread::sleep(Duration::from_millis(20));
    }
    h.dispatch_command(CM_FOCUS_CHANGED, Some(Box::new(false)));
    pty(&mut h, "Kiro:f").write_input(b"\r");
    let start = Instant::now();
    let mut text = String::new();
    while !text.contains("END") && start.elapsed() < Duration::from_secs(10) {
        h.run_cycles(1);
        std::thread::sleep(Duration::from_millis(20));
        text = pty(&mut h, "Kiro:f").get_content(10).join("\n");
    }
    assert!(text.contains("GOT[^[[O]END"), "terminal: {text:?}");
}
