// Marker for mcp-lint: #[cfg(test)]
use super::*;

#[test]
fn the_canvas_grows_and_cuts_trailing_blanks() {
    let mut c = Canvas::new();
    c.put(3, 1, 'x', Role::Text);
    assert_eq!(c.height(), 2);
    assert_eq!(c.width(), 4);
    assert_eq!(c.to_text(), "\n   x");
}

#[test]
fn a_wide_character_takes_two_cells_and_prints_once() {
    let mut c = Canvas::new();
    c.text(0, 0, "a你b", Role::Text);
    assert_eq!(c.width(), 4);
    assert_eq!(c.to_text(), "a你b");
}

#[test]
fn a_cell_keeps_its_role() {
    let mut c = Canvas::new();
    c.put(0, 0, '│', Role::Lane);
    assert_eq!(c.get(0, 0).map(|c| c.role()), Some(Role::Lane));
    assert_eq!(c.get(5, 5), None);
    assert_eq!(c.ch_at(5, 5), ' ');
}
