//! Where the lanes go: the column of each lifeline, wide enough for the
//! boxes, the messages between lanes and the notes.

use super::message::Message;
use super::model::{Event, SequenceModel};
use super::note::{Note, NotePlace};
use crate::diagram::width::text_width;

/// Cells a lane's box takes: label, a space and a border on each side.
pub(super) fn box_width(label: &str) -> usize {
    text_width(label) + 4
}

/// Cells a note's box takes.
pub(super) fn note_width(text: &str) -> usize {
    text_width(text) + 4
}

/// How far a lane's things reach left and right of its lifeline.
#[derive(Clone, Copy)]
struct Reach {
    left: usize,
    right: usize,
}

impl Reach {
    fn of_box(width: usize) -> Self {
        Self {
            left: width / 2,
            right: width - 1 - width / 2,
        }
    }

    fn widen(&mut self, other: Reach) {
        self.left = self.left.max(other.left);
        self.right = self.right.max(other.right);
    }
}

/// Lifeline column of every lane.
pub fn centers(model: &SequenceModel) -> Vec<usize> {
    let mut reach: Vec<Reach> = model
        .participants()
        .iter()
        .map(|p| Reach::of_box(box_width(p.label())))
        .collect();
    let mut needs: Vec<(usize, usize, usize)> = Vec::new();
    for event in model.events() {
        match event {
            Event::Message(m) => message_demand(m, &mut reach, &mut needs),
            Event::Note(n) => note_demand(n, &mut reach, &mut needs),
        }
    }
    place(&reach, &needs)
}

fn message_demand(m: &Message, reach: &mut [Reach], needs: &mut Vec<(usize, usize, usize)>) {
    let tw = text_width(m.text());
    if m.from() == m.to() {
        reach[m.from()].widen(Reach {
            left: 0,
            right: 4 + tw.max(1),
        });
        return;
    }
    let (lo, hi) = (m.from().min(m.to()), m.from().max(m.to()));
    needs.push((lo, hi, (tw + 3).max(4)));
}

fn note_demand(n: &Note, reach: &mut [Reach], needs: &mut Vec<(usize, usize, usize)>) {
    let w = note_width(n.text());
    match n.place() {
        NotePlace::Over(a, b) if a == b => reach[a].widen(Reach::of_box(w)),
        NotePlace::Over(a, b) => needs.push((a, b, w.saturating_sub(5).max(1))),
        NotePlace::LeftOf(a) => reach[a].widen(Reach { left: w + 1, right: 0 }),
        NotePlace::RightOf(a) => reach[a].widen(Reach { left: 0, right: w + 1 }),
    }
}

/// Left to right: each lane as close as its neighbour and the pairs it must
/// span allow.
fn place(reach: &[Reach], needs: &[(usize, usize, usize)]) -> Vec<usize> {
    let mut xs: Vec<usize> = Vec::with_capacity(reach.len());
    for j in 0..reach.len() {
        let mut x = reach[j].left + 1;
        if j > 0 {
            x = xs[j - 1] + reach[j - 1].right + reach[j].left + 2;
        }
        for (lo, _, need) in needs.iter().filter(|(_, hi, _)| *hi == j) {
            x = x.max(xs[*lo] + need);
        }
        xs.push(x);
    }
    xs
}

#[cfg(test)]
#[path = "columns_tests.rs"]
mod tests;
