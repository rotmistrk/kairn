// Marker for mcp-lint: #[cfg(test)]
//! Tcl `editor undo` and `editor redo` step the focused editor's history,
//! as M-x undo and redo do.

mod fixtures;
mod helpers;

use fixtures::keymap::mx;
use fixtures::keys::keys;
use fixtures::session::open_session;

#[test]
fn tcl_editor_undo_and_redo_work() {
    let mut s = open_session("bins.txt", "aisle four\n", 100, 30);
    keys(&mut s.h, "dd");
    mx(&mut s.h, "if 1 {editor undo}");
    assert_eq!(s.saved(), "aisle four\n", "undone");
    mx(&mut s.h, "if 1 {editor redo}");
    assert_eq!(s.saved(), "", "redone");
}
