//! Fitting labels: forms and priorities on the bar, pages in a menu.

use super::keys_fit::{fit, full_text};
use crate::keymap::{LabelForm, StatusItem, StatusLine, Verbosity};

fn items(labels: &[(&str, i32)]) -> Vec<StatusItem> {
    labels.iter().map(|(t, p)| StatusItem::new(t.to_string(), *p)).collect()
}

/// "~F1~:Help" (6), "~F5~:Zoom" (5), "~C-q~:Quit" (9), each with a short
/// form and the keys alone.
fn app_keys() -> Vec<StatusItem> {
    let forms = |long: &str, short: &str, keys: &str, priority| {
        StatusItem::new(long.to_string(), priority)
            .with_form(LabelForm::Compact, short.to_string())
            .with_form(LabelForm::Abbr, keys.to_string())
    };
    vec![
        forms("~F1~:Help", "~F1~:H", "~F1~", 6),
        forms("~F5~:Zoom", "~F5~:Z", "~F5~", 5),
        forms("~C-q~:Quit", "~C-q~:Q", "~C-q~", 9),
    ]
}

#[test]
fn a_fixed_form_bar_drops_the_lowest_priorities_and_keeps_the_order() {
    let line = StatusLine::bar(app_keys(), Verbosity::Fixed(LabelForm::Expanded));
    assert_eq!(fit(&line, 80, 0), full_text(&line));
    assert_eq!(fit(&line, 17, 0), "~F1~:Help  ~C-q~:Quit");
    assert_eq!(fit(&line, 9, 0), "~C-q~:Quit");
}

#[test]
fn auto_shortens_the_lowest_priority_first() {
    let line = StatusLine::bar(app_keys(), Verbosity::Auto);
    assert_eq!(fit(&line, 80, 0), "~F1~:Help  ~F5~:Zoom  ~C-q~:Quit");
    assert_eq!(fit(&line, 23, 0), "~F1~:Help  ~F5~:Z  ~C-q~:Quit", "zoom short");
    assert_eq!(fit(&line, 21, 0), "~F1~:Help  ~F5~  ~C-q~:Quit", "zoom keys only");
    assert_eq!(fit(&line, 18, 0), "~F1~:H  ~F5~  ~C-q~:Quit", "then help short");
    assert_eq!(fit(&line, 11, 0), "~F1~  ~F5~  ~C-q~", "all keys only");
    assert_eq!(fit(&line, 8, 0), "~F1~  ~C-q~", "then the lowest hides");
}

#[test]
fn a_fixed_short_form_is_the_natural_width() {
    let line = StatusLine::bar(app_keys(), Verbosity::Fixed(LabelForm::Compact));
    assert_eq!(full_text(&line), "~F1~:H  ~F5~:Z  ~C-q~:Q");
    assert_eq!(fit(&line, 80, 0), full_text(&line));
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
