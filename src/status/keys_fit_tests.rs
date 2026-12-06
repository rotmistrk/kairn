//! Fitting labels: priorities on the bar, pages in a menu.

use super::keys_fit::{fit, full_text};
use crate::keymap::{StatusItem, StatusLine};

fn items(labels: &[(&str, i32)]) -> Vec<StatusItem> {
    labels.iter().map(|(t, p)| StatusItem::new(t.to_string(), *p)).collect()
}

#[test]
fn a_narrow_bar_drops_the_lowest_priorities_and_keeps_the_order() {
    let line = StatusLine::bar(items(&[("~F1~:Help", 6), ("~F5~:Zoom", 5), ("~C-q~:Quit", 9)]));
    assert_eq!(fit(&line, 80, 0), full_text(&line));
    assert_eq!(fit(&line, 17, 0), "~F1~:Help  ~C-q~:Quit");
    assert_eq!(fit(&line, 9, 0), "~C-q~:Quit");
}

#[test]
fn a_menu_pages_and_says_how_many_more() {
    let line = StatusLine::menu(
        Some("win:".to_string()),
        items(&[("~s~:split-h", 5), ("~v~:split-v", 5), ("~o~:close-other", 5)]),
    );
    assert_eq!(fit(&line, 80, 0), "win:  ~s~:split-h  ~v~:split-v  ~o~:close-other");
    let first = fit(&line, 36, 0);
    assert_eq!(first, "win:  ~s~:split-h  ~v~:split-v  +1…");
    assert_eq!(fit(&line, 36, 1), "win:  ~o~:close-other  +2…");
    assert_eq!(fit(&line, 36, 2), first, "the pages wrap around");
}

#[test]
fn a_label_wider_than_the_room_still_gets_a_page() {
    let line = StatusLine::menu(None, items(&[("~x~:a-very-long-command-name", 5)]));
    assert_eq!(fit(&line, 10, 0), "~x~:a-very-long-command-name");
}
