// Marker for mcp-lint: #[cfg(test)]
//! Classes `editor.normal` / `editor.insert`: the vim editor's keys come
//! from the live bindings, with counts, sequences, and keys that run Tcl.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, ring_has};
use fixtures::keys::{escape, keys};
use fixtures::session::{open_session, Session};

/// A small runbook, one step per line.
const STEPS: &str = "stop the picking service\ndrain the queue\nrotate the logs\nstart the service\n";

fn session() -> Session {
    open_session("runbook.txt", STEPS, 100, 30)
}

#[test]
fn a_new_normal_key_runs_its_action_and_an_unbound_sequence_stops() {
    let mut s = session();
    mx(&mut s.h, "keymap bind editor.normal Q delete-line");
    mx(&mut s.h, "keymap unbind editor.normal {d d}");
    keys(&mut s.h, "Q");
    keys(&mut s.h, "dd");
    assert_eq!(
        s.saved(),
        "drain the queue\nrotate the logs\nstart the service\n",
        "Q deleted the first line; dd did nothing"
    );
}

#[test]
fn a_count_works_with_a_rebound_key() {
    let mut s = session();
    mx(&mut s.h, "keymap bind editor.normal Z file-end");
    keys(&mut s.h, "3ZQ");
    mx(&mut s.h, "keymap bind editor.normal Q delete-line");
    keys(&mut s.h, "3Z");
    keys(&mut s.h, "Q");
    assert_eq!(
        s.saved(),
        "stop the picking service\ndrain the queue\nstart the service\n"
    );
}

#[test]
fn an_insert_key_can_run_tcl_like_an_electric_pair() {
    let mut s = session();
    mx(&mut s.h, "keymap bind editor.insert ( {editor insert \"()\"}");
    assert!(!ring_has(&s.h, &["keymap bind"]), "bound without error");
    keys(&mut s.h, "A (");
    escape(&mut s.h);
    let saved = s.saved();
    assert!(saved.starts_with("stop the picking service ()\n"), "{saved}");
}

#[test]
fn the_editor_help_lists_the_live_bindings() {
    let mut s = session();
    mx(&mut s.h, "keymap bind editor.normal Q delete-line");
    let page = kairn::help_topics::generate_topic("editor", &s.h.state.key_bindings());
    let line = page.lines().find(|l| l.contains("delete-line — Delete the line"));
    assert!(line.is_some_and(|l| l.contains("d d") && l.contains('Q')), "{page}");
}
