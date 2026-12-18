// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::diagram::cell::Role;

fn text(rows: &[Vec<LayoutCell>]) -> Vec<String> {
    rows.iter().map(|r| r.iter().map(|c| c.ch()).collect()).collect()
}

fn canvas() -> Canvas {
    let mut c = Canvas::new();
    c.text(0, 0, "abcdef", Role::Text);
    c.text(0, 1, "你好xy", Role::Label);
    c.text(0, 2, "last", Role::Note);
    c
}

#[test]
fn the_window_shows_the_chosen_rows_and_columns() {
    let styles = DiagramStyles::from_palette();
    assert_eq!(text(&paint(&canvas(), (0, 0), (2, 80), &styles)), ["abcdef", "你好xy"]);
    assert_eq!(text(&paint(&canvas(), (1, 0), (2, 80), &styles)), ["你好xy", "last"]);
    assert_eq!(text(&paint(&canvas(), (0, 2), (1, 3), &styles)), ["cde"]);
}

#[test]
fn a_cut_through_a_wide_character_leaves_a_space() {
    let styles = DiagramStyles::from_palette();
    assert_eq!(text(&paint(&canvas(), (1, 1), (1, 80), &styles)), [" 好xy"]);
}

#[test]
fn a_window_past_the_end_of_a_row_is_empty() {
    let styles = DiagramStyles::from_palette();
    assert_eq!(text(&paint(&canvas(), (0, 50), (1, 10), &styles)), [""]);
}

#[test]
fn cells_take_the_style_of_their_role() {
    let styles = DiagramStyles::from_palette();
    let rows = paint(&canvas(), (0, 0), (3, 80), &styles);
    assert_eq!(rows[0][0].style(), styles.of(Role::Text));
    assert_eq!(rows[2][0].style(), styles.of(Role::Note));
}
