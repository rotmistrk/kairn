// Marker for mcp-lint: #[cfg(test)]
//! Test helper: every box drawn on a canvas is whole. Canvas columns are
//! display columns (a wide character takes two), so a box broken by a
//! miscounted width shows here as a corner without its partner.

use super::canvas::Canvas;
use super::cell::Role;
use super::graph::node::Shape;

/// The corners of every node shape (top left, top right, bottom left, bottom right).
fn shapes() -> [[char; 4]; 3] {
    [Shape::Rect, Shape::Round, Shape::Decision].map(Shape::corners)
}

/// Every top-left corner has its three partners and unbroken sides.
pub fn assert_frames_whole(canvas: &Canvas) {
    for y in 0..canvas.height() {
        for x in 0..canvas.row(y).len() {
            let ch = canvas.ch_at(x, y);
            let corners = shapes()
                .into_iter()
                .find(|c| c[0] == ch && starts_box(canvas, x, y, ch));
            if let Some([_, tr, bl, br]) = corners {
                check_box(canvas, (x, y), (tr, bl, br));
            }
        }
    }
}

/// `ch` at (x, y) opens a box: it is part of a frame (not a connector line)
/// and a border runs right from it.
fn starts_box(canvas: &Canvas, x: usize, y: usize, ch: char) -> bool {
    let frame = canvas.get(x, y).is_some_and(|c| c.role() == Role::Frame);
    let next = canvas.ch_at(x + 1, y);
    frame && ch != '╲' && matches!(next, '─' | '┴' | '┬')
}

fn check_box(canvas: &Canvas, at: (usize, usize), corners: (char, char, char)) {
    let (x0, y0) = at;
    let (tr, bl, br) = corners;
    let pic = canvas.to_text();
    let x1 = (x0 + 1..canvas.row(y0).len()).find(|&x| canvas.ch_at(x, y0) == tr);
    let Some(x1) = x1 else {
        panic!("no {tr} right of ({x0},{y0}):\n{pic}");
    };
    let y1 = (y0 + 1..canvas.height()).find(|&y| canvas.ch_at(x0, y) == bl);
    let Some(y1) = y1 else {
        panic!("no {bl} below ({x0},{y0}):\n{pic}");
    };
    assert_eq!(canvas.ch_at(x1, y1), br, "box ({x0},{y0})-({x1},{y1}) corner:\n{pic}");
    for y in y0 + 1..y1 {
        for x in [x0, x1] {
            let side = canvas.ch_at(x, y);
            assert!("│├┤<>".contains(side), "side of box at ({x},{y}) is {side:?}:\n{pic}");
        }
    }
}
