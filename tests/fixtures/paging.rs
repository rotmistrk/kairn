//! PgUp/PgDn behavior check shared by the paging tests.
//!
//! Each scrollable view is filled with several pages of items carrying
//! unique zero-padded tokens (`row-0042`), so the visible window can be read
//! from the screen. No token is a substring of another.
#![allow(dead_code)]

use txv_core::event::{KeyCode, KeyMod};

use crate::helpers::TestHarness;

/// `count` unique tokens: `prefix-0000`, `prefix-0001`, ...
pub fn tokens(prefix: &str, count: usize) -> Vec<String> {
    (0..count).map(|i| format!("{prefix}-{i:04}")).collect()
}

/// Screen rows above the status bar.
fn body(h: &TestHarness) -> Vec<String> {
    let height = h.backend.buffer().map_or(0, |b| b.height());
    (0..height.saturating_sub(1)).map(|y| h.row(y)).collect()
}

/// Indices of `items` visible on screen, ascending.
pub fn visible(h: &TestHarness, items: &[String]) -> Vec<usize> {
    let rows = body(h);
    (0..items.len())
        .filter(|&i| rows.iter().any(|r| r.contains(items[i].as_str())))
        .collect()
}

/// Run UI cycles until some item is visible (background work such as grep
/// or git status finishes on another thread). Fails after 5 seconds.
pub fn wait_for_items(h: &mut TestHarness, items: &[String], what: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while visible(h, items).is_empty() {
        assert!(
            std::time::Instant::now() < deadline,
            "{what}: items never appeared:\n{}",
            h.screen_text()
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run_cycles(1);
    }
}

fn press(h: &mut TestHarness, code: KeyCode) {
    h.inject_key(code, KeyMod::default());
    h.run_cycles(2);
}

/// PgDn moves the visible window forward by about a page, a second PgDn
/// moves it further, and PgUp twice returns to the start. The view must
/// already be focused and showing its first page.
pub fn assert_pages(h: &mut TestHarness, items: &[String], what: &str) {
    let start = visible(h, items);
    assert!(
        !start.is_empty(),
        "{what}: no items visible before paging:\n{}",
        h.screen_text()
    );
    let page = start.len();
    assert!(
        start.last().copied().unwrap_or(0) + 1 < items.len(),
        "{what}: content must be longer than one page ({page} visible of {})\n{}",
        items.len(),
        h.screen_text()
    );
    let first = start[0];

    press(h, KeyCode::PageDown);
    let after_one = visible(h, items);
    let first_one = after_one.first().copied().unwrap_or(first);
    assert!(
        first_one >= first + (page / 2).max(1),
        "{what}: PgDn should move about a page ({page}); first visible {first} -> {first_one}\n{}",
        h.screen_text()
    );

    press(h, KeyCode::PageDown);
    let first_two = visible(h, items).first().copied().unwrap_or(first_one);
    assert!(
        first_two > first_one,
        "{what}: second PgDn should move further: {first_one} -> {first_two}"
    );

    press(h, KeyCode::PageUp);
    press(h, KeyCode::PageUp);
    let back = visible(h, items);
    assert_eq!(
        back.first().copied(),
        Some(first),
        "{what}: PgUp twice should return to the first page\n{}",
        h.screen_text()
    );
}

/// Same check for views that open at the END of their content (newest at
/// the bottom, e.g. Messages): PgUp moves back about a page, again further,
/// and PgDn twice returns to the end.
pub fn assert_pages_from_end(h: &mut TestHarness, items: &[String], what: &str) {
    let start = visible(h, items);
    assert!(
        !start.is_empty(),
        "{what}: no items visible before paging:\n{}",
        h.screen_text()
    );
    let page = start.len();
    let last = start.last().copied().unwrap_or(0);
    assert!(
        start[0] > 0,
        "{what}: content must be longer than one page ({page} visible)"
    );

    press(h, KeyCode::PageUp);
    let last_one = visible(h, items).last().copied().unwrap_or(last);
    assert!(
        last_one + (page / 2).max(1) <= last,
        "{what}: PgUp should move back about a page ({page}); last visible {last} -> {last_one}\n{}",
        h.screen_text()
    );

    press(h, KeyCode::PageUp);
    let last_two = visible(h, items).last().copied().unwrap_or(last_one);
    assert!(
        last_two < last_one,
        "{what}: second PgUp should move further: {last_one} -> {last_two}"
    );

    press(h, KeyCode::PageDown);
    press(h, KeyCode::PageDown);
    let back = visible(h, items);
    assert_eq!(
        back.last().copied(),
        Some(last),
        "{what}: PgDn twice should return to the end\n{}",
        h.screen_text()
    );
}

/// Lines of generated text (help pages) usable as screen tokens, in order:
/// trimmed, at least 16 chars, at most `max_width` chars (so a panel row
/// shows them whole), occurring once, and not contained in any other line.
pub fn distinct_lines(text: &str, max_width: usize) -> Vec<String> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| l.chars().count() >= 16)
        .collect();
    lines
        .iter()
        .enumerate()
        .filter(|(i, l)| {
            l.chars().count() <= max_width && lines.iter().enumerate().all(|(j, o)| j == *i || !o.contains(*l))
        })
        .map(|(_, l)| l.to_string())
        .collect()
}
