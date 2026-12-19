//! Subgraph frames: a box with the title in its top border, drawn after
//! everything else on blank cells only, so arrows crossing it stay whole.

use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;
use crate::diagram::width::text_width;

/// A frame from `top_left` to `bottom_right` (both inclusive) titled `title`.
pub fn draw_frame(canvas: &mut Canvas, title: &str, top_left: (usize, usize), bottom_right: (usize, usize)) {
    let (x0, y0) = top_left;
    let (x1, y1) = bottom_right;
    let mut put = |x: usize, y: usize, ch: char| {
        if canvas.ch_at(x, y) == ' ' {
            canvas.put(x, y, ch, Role::Lane);
        }
    };
    for x in x0 + 1..x1 {
        put(x, y0, '─');
        put(x, y1, '─');
    }
    for y in y0 + 1..y1 {
        put(x0, y, '│');
        put(x1, y, '│');
    }
    put(x0, y0, '┌');
    put(x1, y0, '┐');
    put(x0, y1, '└');
    put(x1, y1, '┘');
    if !title.is_empty() {
        let text = format!(" {title} ");
        let len = text_width(&text);
        // The top line where no arrow crosses it, else the bottom line, else top left.
        let (x, y) = title_at(canvas, (x0, x1, y0), len)
            .map(|x| (x, y0))
            .or_else(|| title_at(canvas, (x0, x1, y1), len).map(|x| (x, y1)))
            .unwrap_or((x0 + 2, y0));
        canvas.text(x, y, &text, Role::Note);
    }
}

/// The first stretch of a frame line (columns `x0..=x1`, row `y`) no arrow crosses.
fn title_at(canvas: &Canvas, line: (usize, usize, usize), len: usize) -> Option<usize> {
    let (x0, x1, y) = line;
    let free =
        |x: usize| matches!(canvas.ch_at(x, y), '─' | ' ') && canvas.get(x, y).is_none_or(|c| c.role() != Role::Line);
    let last = x1.saturating_sub(len + 1);
    (x0 + 2..=last).find(|&s| (s..s + len).all(free))
}
