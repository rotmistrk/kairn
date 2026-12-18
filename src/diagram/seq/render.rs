//! Draw a sequence diagram on a canvas.

use super::columns::{box_width, centers};
use super::model::{Event, SequenceModel};
use super::participant::Participant;
use super::render_message::draw_message;
use super::render_note::draw_note;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::{Cell, Role};
use crate::diagram::width::text_width;

/// Rows of a lane's box.
const BOX_ROWS: usize = 3;

/// The picture of `model`: lane boxes on top, one row group per event,
/// lifelines between, the boxes again at the bottom.
pub fn render(model: &SequenceModel) -> Canvas {
    let mut canvas = Canvas::new();
    if model.participants().is_empty() {
        return canvas;
    }
    let xs = centers(model);
    draw_boxes(&mut canvas, model.participants(), &xs, 0);
    let mut y = BOX_ROWS + 1;
    for event in model.events() {
        y += match event {
            Event::Message(m) => draw_message(&mut canvas, &xs, m, y),
            Event::Note(n) => draw_note(&mut canvas, &xs, n, y),
        };
    }
    let footer = y + 1;
    draw_lanes(&mut canvas, &xs, BOX_ROWS, footer);
    draw_boxes(&mut canvas, model.participants(), &xs, footer);
    canvas
}

fn draw_boxes(canvas: &mut Canvas, participants: &[Participant], xs: &[usize], y: usize) {
    for (p, &center) in participants.iter().zip(xs) {
        let w = box_width(p.label());
        let x0 = center - w / 2;
        let corners = if p.is_actor() {
            ['╭', '╮', '╰', '╯']
        } else {
            ['┌', '┐', '└', '┘']
        };
        draw_frame(canvas, (x0, y), (w, BOX_ROWS), corners);
        canvas.text(x0 + 2, y + 1, p.label(), Role::Text);
    }
}

/// A frame of `size` (width, height) at `at`, with `corners` (tl, tr, bl, br); the inside is blanked.
pub(super) fn draw_frame(canvas: &mut Canvas, at: (usize, usize), size: (usize, usize), corners: [char; 4]) {
    let (x0, y0) = at;
    let (w, h) = size;
    let (x1, y1) = (x0 + w - 1, y0 + h - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let ch = match (x == x0, x == x1, y == y0, y == y1) {
                (true, _, true, _) => corners[0],
                (_, true, true, _) => corners[1],
                (true, _, _, true) => corners[2],
                (_, true, _, true) => corners[3],
                (_, _, true, _) | (_, _, _, true) => '─',
                (true, ..) | (_, true, ..) => '│',
                _ => ' ',
            };
            canvas.put(x, y, ch, Role::Frame);
        }
    }
}

/// Lifelines on every still blank cell of rows `from..to` in the lane columns.
fn draw_lanes(canvas: &mut Canvas, xs: &[usize], from: usize, to: usize) {
    for y in from..to {
        for &x in xs {
            if canvas.get(x, y).is_none_or(|c| c == Cell::BLANK) {
                canvas.put(x, y, '┆', Role::Lane);
            }
        }
    }
}

/// `text` centred between columns `lo` and `hi` (exclusive), or from `lo` if it does not fit.
pub(super) fn centred(lo: usize, hi: usize, text: &str) -> usize {
    let room = hi.saturating_sub(lo);
    lo + room.saturating_sub(text_width(text)) / 2
}

#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;
