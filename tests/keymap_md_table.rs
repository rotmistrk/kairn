// Marker for mcp-lint: #[cfg(test)]
//! Classes `md-table.normal` / `md-table.insert`: the keys that act on a
//! rendered Markdown table come from the live bindings.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, ring_has};
use fixtures::keys::{goto_line, keys};
use fixtures::screen::cursor_pos;
use fixtures::session::{open_session, Session};

/// An on-call table: three rows under the header.
const DOC: &str =
    "# On call\n\n| week | primary | backup |\n|---|---|---|\n| 49 | ana | bo |\n| 50 | cy | di |\n| 51 | ed | fay |\n";

fn session() -> Session {
    let mut s = open_session("oncall.md", DOC, 100, 30);
    goto_line(&mut s.h, 5);
    s
}

#[test]
fn a_rebound_table_key_moves_a_cell_and_the_old_one_is_the_editors_again() {
    let mut s = session();
    let start = cursor_pos(&s.h);
    mx(&mut s.h, "keymap bind md-table.normal L right");
    mx(&mut s.h, "keymap unbind md-table.normal o");
    keys(&mut s.h, "L");
    let moved = cursor_pos(&s.h);
    assert_eq!(moved.0, start.0, "same row");
    assert!(moved.1 > start.1, "L moved right: {start:?} -> {moved:?}");
    keys(&mut s.h, "o");
    keys(&mut s.h, "standby");
    fixtures::keys::escape(&mut s.h);
    let saved = s.saved();
    assert!(
        saved.contains("\nstandby\n"),
        "o opened a plain line, not a table row:\n{saved}"
    );
}

#[test]
fn table_keys_bind_only_table_actions() {
    let mut s = session();
    mx(&mut s.h, "keymap bind md-table.normal x build");
    assert!(ring_has(&s.h, &["'build' is not an action of 'md-table.normal'"]));
}
