// Marker for mcp-lint: #[cfg(test)]
use super::*;

fn drawn(grid: &LineGrid) -> String {
    let mut c = Canvas::new();
    grid.paint(&mut c);
    c.to_text()
}

#[test]
fn a_corner_joins_a_vertical_and_a_horizontal() {
    let mut g = LineGrid::new();
    g.vertical(0, 0, 2);
    g.horizontal(2, 0, 3);
    assert_eq!(drawn(&g), "│\n│\n└───");
}

#[test]
fn a_fan_out_gets_a_tee_and_a_crossing_gets_a_cross() {
    let mut g = LineGrid::new();
    g.horizontal(1, 0, 4);
    g.vertical(2, 0, 1);
    g.vertical(0, 1, 2);
    g.vertical(4, 1, 2);
    assert_eq!(drawn(&g), "  │\n┌─┴─┐\n│   │");
    let mut x = LineGrid::new();
    x.horizontal(1, 0, 2);
    x.vertical(1, 0, 2);
    assert_eq!(drawn(&x), " │\n─┼─\n │");
}

#[test]
fn dotted_and_thick_lines_keep_their_style_except_at_joins() {
    let mut g = LineGrid::new();
    g.set_style(LineStyle::Dotted);
    g.vertical(0, 0, 2);
    g.set_style(LineStyle::Thick);
    g.horizontal(2, 0, 2);
    assert_eq!(drawn(&g), "┆\n┆\n└━━");
}

#[test]
fn lines_do_not_cover_what_is_already_on_the_canvas() {
    let mut c = Canvas::new();
    c.put(1, 0, 'X', Role::Text);
    let mut g = LineGrid::new();
    g.horizontal(0, 0, 2);
    g.paint(&mut c);
    assert_eq!(c.to_text(), "─X─");
}
