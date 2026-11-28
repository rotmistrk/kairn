//! CellText — a table cell's text as it is drawn.
//!
//! In the file a pipe inside a cell is written `\|` and a line break
//! `<br>` (also `<br/>`, `<br />`). On screen the first shows as `|` and
//! the second as a break. Positions in the file text (the editor's cursor)
//! and positions in the drawn text are mapped both ways; a position inside
//! an escape or tag maps to the character it stands for.

use std::iter::repeat_n;

/// The drawn character that stands for a line break.
pub const BREAK: char = '\n';

const TAGS: [&str; 3] = ["<br>", "<br/>", "<br />"];

/// Drawn characters and where each file character lands among them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellText {
    chars: Vec<char>,
    /// For each file character offset (and one past the end): the index of
    /// the drawn character it belongs to.
    raw_to_drawn: Vec<usize>,
}

impl CellText {
    /// The drawn form of the file text `raw` (a cell's trimmed text).
    pub fn parse(raw: &str) -> Self {
        let src: Vec<char> = raw.chars().collect();
        let mut chars = Vec::with_capacity(src.len());
        let mut raw_to_drawn = Vec::with_capacity(src.len() + 1);
        let mut i = 0;
        while i < src.len() {
            let (drawn, used) = next_drawn(&src, i);
            raw_to_drawn.extend(repeat_n(chars.len(), used));
            chars.push(drawn);
            i += used;
        }
        raw_to_drawn.push(chars.len());
        Self { chars, raw_to_drawn }
    }

    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    /// Index of the drawn character for file offset `raw` (past the end
    /// maps to the end).
    pub fn drawn_index(&self, raw: usize) -> usize {
        let last = self.raw_to_drawn.len() - 1;
        self.raw_to_drawn[raw.min(last)]
    }

    /// First file offset of drawn character `drawn` (past the end maps to
    /// the end of the file text).
    pub fn raw_offset(&self, drawn: usize) -> usize {
        if drawn >= self.chars.len() {
            return self.raw_to_drawn.len() - 1;
        }
        self.raw_to_drawn.iter().position(|d| *d == drawn).unwrap_or(0)
    }
}

/// The drawn character at `src[i..]` and how many file characters it uses.
fn next_drawn(src: &[char], i: usize) -> (char, usize) {
    if src[i] == '\\' && src.get(i + 1) == Some(&'|') {
        return ('|', 2);
    }
    if src[i] == '<' {
        for tag in TAGS {
            let tag: Vec<char> = tag.chars().collect();
            if src[i..].starts_with(&tag) {
                return (BREAK, tag.len());
            }
        }
    }
    (src[i], 1)
}

#[cfg(test)]
#[path = "cell_text_tests.rs"]
mod tests;
