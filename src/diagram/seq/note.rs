//! A note beside or across lanes.

/// Where a note sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotePlace {
    /// Over lanes `first..=last` (one lane when equal).
    Over(usize, usize),
    LeftOf(usize),
    RightOf(usize),
}

/// A note with its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    place: NotePlace,
    text: String,
}

impl Note {
    pub fn new(place: NotePlace, text: &str) -> Self {
        Self {
            place,
            text: text.to_string(),
        }
    }

    pub fn place(&self) -> NotePlace {
        self.place
    }
    pub fn text(&self) -> &str {
        &self.text
    }
}
