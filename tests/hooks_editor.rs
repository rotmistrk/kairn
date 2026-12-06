// Marker for mcp-lint: #[cfg(test)]
//! Hook events of the editor fire, with the documented filter text:
//! char-inserted, char-deleted, word-completed, mode-changed,
//! selection-changed and paste. Each hook puts a marker in the messages.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, ring, ring_count, ring_has};
use fixtures::keys::{escape, key, keys};
use fixtures::session::{open_session, Session};
use txv_core::event::{KeyCode, KeyMod};

fn session() -> Session {
    open_session("picking.txt", "aisle four\n", 100, 30)
}

/// `hook add <event> ?-filter <f>?` that logs `marker`.
fn hook(s: &mut Session, event: &str, filter: Option<&str>, marker: &str) {
    let filter = filter.map(|f| format!("-filter {{{f}}} ")).unwrap_or_default();
    mx(
        &mut s.h,
        &format!("hook add {event} {filter}{{view message info hook {marker}}}"),
    );
}

fn count(s: &Session, marker: &str) -> u32 {
    ring_count(&s.h, marker)
}

#[test]
fn char_inserted_fires_for_the_typed_character() {
    let mut s = session();
    hook(&mut s, "char-inserted", Some("("), "paren-typed");
    keys(&mut s.h, "Ab(");
    assert_eq!(count(&s, "paren-typed"), 1, "{:?}", ring(&s.h));
}

#[test]
fn char_deleted_fires_with_the_deleted_character() {
    let mut s = session();
    hook(&mut s, "char-deleted", Some("z"), "z-deleted");
    keys(&mut s.h, "Axz");
    key(&mut s.h, KeyCode::Backspace, KeyMod::NONE);
    assert_eq!(count(&s, "z-deleted"), 1, "{:?}", ring(&s.h));
    key(&mut s.h, KeyCode::Backspace, KeyMod::NONE);
    assert_eq!(count(&s, "z-deleted"), 1, "x is not z");
}

#[test]
fn word_completed_fires_when_a_word_ends() {
    let mut s = session();
    hook(&mut s, "word-completed", Some("todo"), "todo-word");
    keys(&mut s.h, "A todo");
    assert_eq!(count(&s, "todo-word"), 0, "the word is not finished yet");
    keys(&mut s.h, " ");
    assert_eq!(count(&s, "todo-word"), 1, "{:?}", ring(&s.h));
}

#[test]
fn mode_changed_fires_with_the_new_mode() {
    let mut s = session();
    hook(&mut s, "mode-changed", Some("insert"), "to-insert");
    hook(&mut s, "mode-changed", Some("normal"), "to-normal");
    keys(&mut s.h, "i");
    escape(&mut s.h);
    assert!(
        ring_has(&s.h, &["to-insert"]) && ring_has(&s.h, &["to-normal"]),
        "{:?}",
        ring(&s.h)
    );
}

#[test]
fn selection_changed_fires_in_visual_mode() {
    let mut s = session();
    hook(&mut s, "selection-changed", Some("visual"), "selected");
    hook(&mut s, "mode-changed", Some("visual"), "to-visual");
    keys(&mut s.h, "l");
    assert_eq!(count(&s, "selected"), 0, "no selection in normal mode");
    keys(&mut s.h, "v");
    let after_v = (count(&s, "to-visual"), count(&s, "selected"));
    keys(&mut s.h, "l");
    let after_l = count(&s, "selected");
    assert_eq!((after_v, after_l), ((1, 1), 2), "{:?}", ring(&s.h));
}

#[test]
fn paste_fires_with_the_pasted_text() {
    let mut s = session();
    hook(&mut s, "paste", Some("aisle*"), "pasted-aisle");
    keys(&mut s.h, "yy");
    mx(&mut s.h, "paste");
    assert!(ring_has(&s.h, &["pasted-aisle"]), "{:?}", ring(&s.h));
}

#[test]
fn a_failing_hook_is_reported() {
    let mut s = session();
    mx(&mut s.h, "hook add mode-changed {error {the hook broke}}");
    keys(&mut s.h, "i");
    assert!(
        ring_has(&s.h, &["mode-changed hook", "the hook broke"]),
        "{:?}",
        ring(&s.h)
    );
}

/// The documented examples work as written: an electric pair, and an
/// abbreviation that replaces the word just finished.
#[test]
fn the_documented_electric_pair_closes_the_paren() {
    let mut s = session();
    mx(&mut s.h, "hook add char-inserted -filter {(} { editor insert {)} }");
    keys(&mut s.h, "A(x");
    escape(&mut s.h);
    assert_eq!(s.saved(), "aisle four(x)\n");
}

#[test]
fn the_documented_abbreviation_replaces_the_finished_word() {
    let mut s = session();
    mx(
        &mut s.h,
        "hook add word-completed -filter todo { editor replace-word {TODO:} }",
    );
    keys(&mut s.h, "A todo x");
    escape(&mut s.h);
    assert_eq!(s.saved(), "aisle four TODO: x\n");
}
