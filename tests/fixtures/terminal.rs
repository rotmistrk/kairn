//! A real terminal tab running a shell script, for scroll-mode tests.
#![allow(dead_code)]

use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use kairn::slots::{insert_tab, SlotId};
use kairn::term_settings::TermSettings;
use txv_core::event::{KeyCode, KeyMod};
use txv_widgets::{PageKeys, PtyTerminal};

use crate::fixtures::tabs::desktop;
use crate::helpers::TestHarness;
use txv_widgets::TabLabel;

/// How long a test waits for the program's output before failing.
const WAIT: Duration = Duration::from_secs(20);

/// A build log of `lines` lines, then `cat`, which echoes what is typed.
pub fn build_log_script(lines: usize) -> String {
    format!("i=1; while [ $i -le {lines} ]; do printf 'out-%04d compiling crate-%d ok\\n' $i $((i % 17)); i=$((i+1)); done; exec cat")
}

/// Open a terminal tab in the tools panel running `script`, focus it and
/// zoom it, and wait until `ready` is on screen.
pub fn open_terminal(h: &mut TestHarness, cwd: &Path, script: &str, cursor_area: u16, ready: &str) {
    let mut term = spawn(cwd, script);
    term.set_cursor_area_lines(cursor_area);
    term.set_page_keys(PageKeys::App);
    show(h, term, ready);
}

/// Like [`open_terminal`], set up the way kairn sets up its tabs.
pub fn open_terminal_with(h: &mut TestHarness, cwd: &Path, script: &str, settings: &TermSettings, ready: &str) {
    let mut term = spawn(cwd, script);
    settings.apply(&mut term);
    show(h, term, ready);
}

fn spawn(cwd: &Path, script: &str) -> PtyTerminal {
    PtyTerminal::spawn_command("sh", &["-c", script], cwd, 100, 30).unwrap_or_else(|e| panic!("spawn sh: {e}"))
}

fn show(h: &mut TestHarness, term: PtyTerminal, ready: &str) {
    insert_tab(desktop(h), SlotId::Tools, TabLabel::new("Build"), Box::new(term));
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    h.inject_key(KeyCode::F(5), KeyMod::default());
    h.run_cycles(2);
    wait_for(h, ready);
}

/// Run cycles until `text` is on screen; panic with the screen after `WAIT`.
pub fn wait_for(h: &mut TestHarness, text: &str) {
    let start = Instant::now();
    while !h.screen_text().contains(text) {
        if start.elapsed() > WAIT {
            panic!("waited {WAIT:?} for {text:?}:\n{}", h.screen_text());
        }
        h.run_cycles(1);
        sleep(Duration::from_millis(20));
    }
}

/// Let the program's output settle: cycles until the screen stops changing.
pub fn settle(h: &mut TestHarness) {
    let mut last = String::new();
    for _ in 0..50 {
        h.run_cycles(2);
        sleep(Duration::from_millis(20));
        let now = h.screen_text();
        if now == last {
            return;
        }
        last = now;
    }
}

pub fn scroll_key(h: &mut TestHarness) {
    h.inject_key(KeyCode::Up, KeyMod::CTRL.with_shift());
    h.run_cycles(3);
}

pub fn press(h: &mut TestHarness, code: KeyCode) {
    h.inject_key(code, KeyMod::default());
    h.run_cycles(2);
}

/// Line numbers of the build log (`out-0123`) on screen, top to bottom.
pub fn log_lines(h: &TestHarness) -> Vec<usize> {
    h.screen_text()
        .lines()
        .filter_map(|l| {
            let at = l.find("out-")?;
            l.get(at + 4..at + 8)?.parse().ok()
        })
        .collect()
}
