//! Draw one message: a label above a line with a head.

use super::message::{Head, LineKind, Message};
use super::render::centred;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;

fn line_char(kind: LineKind) -> char {
    match kind {
        LineKind::Solid => '─',
        LineKind::Dotted => '┄',
    }
}

/// The head, pointing right or left.
fn head_char(head: Head, right: bool) -> Option<char> {
    match (head, right) {
        (Head::Arrow, true) => Some('▶'),
        (Head::Arrow, false) => Some('◀'),
        (Head::Cross, _) => Some('✕'),
        (Head::Open, true) => Some('▷'),
        (Head::Open, false) => Some('◁'),
        (Head::None, _) => None,
    }
}

/// Draw `m` with its top row at `y`; returns the rows it took.
pub(super) fn draw_message(canvas: &mut Canvas, xs: &[usize], m: &Message, y: usize) -> usize {
    if m.from() == m.to() {
        return draw_self(canvas, xs[m.from()], m, y);
    }
    let (a, b) = (xs[m.from()], xs[m.to()]);
    let (lo, hi) = (a.min(b), a.max(b));
    let right = a < b;
    canvas.text(centred(lo + 1, hi, m.text()), y, m.text(), Role::Label);
    for x in lo + 1..hi {
        canvas.put(x, y + 1, line_char(m.line()), Role::Line);
    }
    canvas.put(
        a,
        y + 1,
        if right {
            '├'
        } else {
            '┤'
        },
        Role::Line,
    );
    canvas.put(
        b,
        y + 1,
        if right {
            '┤'
        } else {
            '├'
        },
        Role::Line,
    );
    if let Some(head) = head_char(m.head(), right) {
        let at = if right {
            hi - 1
        } else {
            lo + 1
        };
        canvas.put(at, y + 1, head, Role::Head);
    }
    2
}

/// A message from a lane to itself: a small loop to the right.
fn draw_self(canvas: &mut Canvas, x: usize, m: &Message, y: usize) -> usize {
    let (h, v) = match m.line() {
        LineKind::Solid => ('─', '│'),
        LineKind::Dotted => ('┄', '┆'),
    };
    canvas.put(x, y, '├', Role::Line);
    canvas.put(x + 1, y, h, Role::Line);
    canvas.put(x + 2, y, h, Role::Line);
    canvas.put(x + 3, y, '┐', Role::Line);
    canvas.put(x + 3, y + 1, v, Role::Line);
    canvas.text(x + 5, y + 1, m.text(), Role::Label);
    canvas.put(x, y + 2, '┤', Role::Line);
    canvas.put(x + 1, y + 2, head_char(m.head(), false).unwrap_or(h), Role::Head);
    canvas.put(x + 2, y + 2, h, Role::Line);
    canvas.put(x + 3, y + 2, '┘', Role::Line);
    3
}
