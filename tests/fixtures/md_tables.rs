//! Helpers for the rendered-table tests: the rollout plan open in a tab,
//! and checks on what a framed table looks like on screen.
#![allow(dead_code)]

use crate::fixtures::plans::rollout_doc;
use crate::fixtures::screen::vertical_lines;
use crate::fixtures::session::{open_session, Session};

/// Width where the whole rollout table fits without wrapping. (Above 200
/// columns kairn switches to its side-by-side layout and the pane shrinks.)
pub const WIDE: u16 = 200;
/// Width where its text columns have to wrap.
pub const NARROW: u16 = 100;
/// Line of the rollout table's header; the delimiter row is next, then 5 rows.
pub const HEADER: usize = 6;

/// The rollout plan open in a tab `width` columns wide.
pub fn rollout(width: u16) -> Session {
    open_session("rollout.md", &rollout_doc(), width, 50)
}

/// 1-based number of the first line of `doc` that starts with `prefix`.
pub fn line_of(doc: &str, prefix: &str) -> usize {
    doc.lines().position(|l| l.starts_with(prefix)).map_or(0, |i| i + 1)
}

/// Every content row of the framed table (not the border lines) has its
/// column lines in the same places.
pub fn assert_frame_straight(table: &[String]) {
    let content: Vec<&String> = table.iter().filter(|r| r.starts_with('│')).collect();
    assert!(content.len() >= 3, "table rows: {table:#?}");
    let want = vertical_lines(content[0]);
    for row in &content {
        assert_eq!(vertical_lines(row), want, "crooked frame in {row:?}\n{table:#?}");
    }
}
