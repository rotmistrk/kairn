// Marker for mcp-lint: #[cfg(test)]
//! Terminal scroll mode on a real terminal tab: Ctrl-Shift-Up toggles it,
//! the history holds still, typing goes to the program in the split view,
//! and the tab and status bar show it.

mod fixtures;
mod helpers;

use fixtures::terminal::{build_log_script, log_lines, open_terminal, press, scroll_key, settle, wait_for};
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};

const LINES: usize = 400;

fn harness(cursor_area: u16) -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "# build\n")]);
    let mut h = TestHarness::with_size(dir.path(), 120, 40);
    h.run_cycles(2);
    open_terminal(&mut h, dir.path(), &build_log_script(LINES), cursor_area, "out-0400");
    settle(&mut h);
    (dir, h)
}

fn status(h: &TestHarness) -> String {
    h.row(39)
}

#[test]
fn ctrl_shift_up_turns_scroll_mode_on_and_off_with_badge_and_status() {
    let (_dir, mut h) = harness(3);
    assert!(!status(&h).contains("SCROLL"));
    scroll_key(&mut h);
    assert!(status(&h).contains("SCROLL 0/"), "status: {}", status(&h));
    assert!(h.row(0).contains("⇅"), "badge on the tab: {}", h.row(0));
    scroll_key(&mut h);
    assert!(!status(&h).contains("SCROLL"), "status: {}", status(&h));
    assert!(!h.row(0).contains("⇅"), "badge gone: {}", h.row(0));
}

#[test]
fn page_up_in_scroll_mode_shows_earlier_lines_and_home_the_oldest() {
    let (_dir, mut h) = harness(3);
    let live = log_lines(&h);
    assert_eq!(live.last(), Some(&LINES));
    scroll_key(&mut h);
    press(&mut h, KeyCode::PageUp);
    let back = log_lines(&h);
    assert!(back[0] < live[0], "earlier lines on top: {back:?} vs {live:?}");
    assert_eq!(
        back.last(),
        Some(&LINES),
        "the live lines stay at the bottom of the split"
    );
    assert!(h.screen_text().contains(" lines "), "the separator shows the gap");
    press(&mut h, KeyCode::Home);
    assert_eq!(log_lines(&h)[0], 1, "Home: the oldest line");
    press(&mut h, KeyCode::Up);
    assert!(status(&h).contains("SCROLL"), "still scrolling");
}

#[test]
fn typing_in_the_split_view_runs_in_the_program_and_keeps_the_history() {
    let (_dir, mut h) = harness(3);
    scroll_key(&mut h);
    press(&mut h, KeyCode::PageUp);
    press(&mut h, KeyCode::PageUp);
    let top = log_lines(&h)[0];
    h.inject_str("deploy-now");
    press(&mut h, KeyCode::Enter);
    wait_for(&mut h, "deploy-now");
    settle(&mut h);
    assert_eq!(log_lines(&h)[0], top, "the history did not move");
    assert!(status(&h).contains("SCROLL"), "scroll mode stays: {}", status(&h));
    assert!(h.row(0).contains("⇅•"), "the dot says output arrived: {}", h.row(0));
}

#[test]
fn without_the_split_typing_leaves_scroll_mode_and_shows_the_cursor() {
    let (_dir, mut h) = harness(0);
    scroll_key(&mut h);
    press(&mut h, KeyCode::PageUp);
    press(&mut h, KeyCode::PageUp);
    assert!(!log_lines(&h).contains(&LINES), "scrolled away from the end");
    h.inject_str("x");
    h.run_cycles(2);
    assert!(!status(&h).contains("SCROLL"));
    assert!(log_lines(&h).contains(&LINES), "back at the live screen");
}

#[test]
fn escape_leaves_scroll_mode() {
    let (_dir, mut h) = harness(3);
    scroll_key(&mut h);
    press(&mut h, KeyCode::PageUp);
    press(&mut h, KeyCode::Esc);
    assert!(!status(&h).contains("SCROLL"));
    assert_eq!(log_lines(&h).last(), Some(&LINES));
}

#[test]
fn page_up_outside_scroll_mode_goes_to_the_program() {
    let (_dir, mut h) = harness(3);
    let before = log_lines(&h);
    press(&mut h, KeyCode::PageUp);
    press(&mut h, KeyCode::Enter);
    wait_for(&mut h, "^[[5~");
    assert!(!status(&h).contains("SCROLL"));
    assert!(log_lines(&h).last() >= before.last(), "the view did not scroll back");
}

#[test]
fn ctrl_shift_up_outside_a_terminal_says_so() {
    let dir = temp_project(&[("notes.txt", "alpha\n")]);
    let mut h = TestHarness::with_size(dir.path(), 120, 40);
    h.run_cycles(2);
    h.inject_key(KeyCode::F(3), KeyMod::default());
    h.run_cycles(1);
    scroll_key(&mut h);
    assert!(status(&h).contains("works in terminal tabs"), "{}", status(&h));
}

#[test]
fn scroll_and_peek_are_commands_and_ctrl_o_is_not_a_default_key() {
    let names: Vec<&str> = kairn::handler_exec::dispatch_table()
        .flat_map(|e| e.names().iter().copied())
        .collect();
    assert!(names.contains(&"scroll") && names.contains(&"peek"), "{names:?}");
    let entries = kairn::help_topic_keys::help_entries(&kairn::keymap::default_bindings());
    let help = kairn::help_topics::generate_topic("terminal", &entries);
    assert!(!help.contains("C-o"), "no C-o in the help: {help}");
    assert!(help.contains("C-S-Up") && help.contains("M-x peek"), "{help}");
}
