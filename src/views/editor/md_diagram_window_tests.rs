// Marker for mcp-lint: #[cfg(test)]
use super::*;

#[test]
fn a_picture_up_to_80_percent_of_the_pane_is_shown_whole() {
    assert_eq!(Window::visible_rows(20, 25), 20);
    assert_eq!(Window::visible_rows(21, 25), 20, "80% of 25 is 20");
    assert_eq!(Window::visible_rows(100, 25), 20);
    assert_eq!(Window::max_top(100, 25), 80);
    assert_eq!(Window::max_top(20, 25), 0);
}

#[test]
fn a_tiny_pane_still_shows_a_few_rows() {
    assert_eq!(Window::visible_rows(50, 2), 3);
}

#[test]
fn a_line_step_is_20_percent_and_a_page_60_percent_of_the_pane() {
    assert_eq!(Window::amount(Step::Line, 50), 10);
    assert_eq!(Window::amount(Step::Page, 50), 30);
    assert_eq!(Window::amount(Step::Line, 3), 1, "never less than one");
}

#[test]
fn moving_down_stops_at_the_end_and_says_so() {
    let mut w = Window::at(4, 0, 0);
    assert!(w.down(10, 25));
    assert!(w.down(10, 25));
    assert!(w.down(10, 25));
    assert_eq!(w.top(), 25, "clamped to the end");
    assert!(!w.down(10, 25), "already at the end: the caller leaves the block");
}

#[test]
fn moving_up_stops_at_the_top_and_says_so() {
    let mut w = Window::at(4, 12, 0);
    assert!(w.up(10));
    assert_eq!(w.top(), 2);
    assert!(w.up(10));
    assert_eq!(w.top(), 0);
    assert!(!w.up(10));
}

#[test]
fn sideways_moves_stay_within_the_picture() {
    let mut w = Window::at(0, 0, 5);
    w.sideways(-10, 40);
    assert_eq!(w.left(), 0);
    w.sideways(100, 40);
    assert_eq!(w.left(), 40);
}
