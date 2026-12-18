//! Draw one note: a framed box over, left of or right of lanes.

use super::columns::note_width;
use super::note::{Note, NotePlace};
use super::render::{centred, draw_frame};
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;

/// Rows of a note's box.
const ROWS: usize = 3;

/// Left column and width of the note's box.
fn bounds(xs: &[usize], note: &Note) -> (usize, usize) {
    let w = note_width(note.text());
    match note.place() {
        NotePlace::Over(a, b) if a == b => (xs[a] - w / 2, w),
        NotePlace::Over(a, b) => {
            let (x0, x1) = (xs[a] - 2, xs[b] + 2);
            (x0, (x1 - x0 + 1).max(w))
        }
        NotePlace::LeftOf(a) => (xs[a] - 1 - w, w),
        NotePlace::RightOf(a) => (xs[a] + 2, w),
    }
}

/// Draw `note` with its top row at `y`; returns the rows it took.
pub(super) fn draw_note(canvas: &mut Canvas, xs: &[usize], note: &Note, y: usize) -> usize {
    let (x0, w) = bounds(xs, note);
    draw_frame(canvas, (x0, y), (w, ROWS), ['┌', '┐', '└', '┘']);
    canvas.text(centred(x0 + 1, x0 + w - 1, note.text()), y + 1, note.text(), Role::Note);
    ROWS
}
