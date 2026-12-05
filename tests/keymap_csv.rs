// Marker for mcp-lint: #[cfg(test)]
//! Class `csv`: keys bound from M-x run at once, unbound keys stop, bad
//! bindings are refused with a message, and the help shows the change.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, ring_has};
use fixtures::keys::keys;
use fixtures::session::{open_session, Session};

/// A warehouse stock export, deliberately not sorted by sku.
const STOCK: &str = "sku,item,qty,price\n\
    W-310,wrench 10mm,42,7.95\n\
    B-120,bolt M6x20,1500,0.12\n\
    S-200,screwdriver PH2,64,4.50\n\
    N-060,nut M6,2200,0.05\n\
    H-450,hammer 450g,18,12.90\n";

fn session() -> Session {
    open_session("stock.csv", STOCK, 100, 30)
}

/// Screen position of `text` (to compare row order).
fn at(s: &Session, text: &str) -> usize {
    let screen = s.h.screen_text();
    screen
        .find(text)
        .unwrap_or_else(|| panic!("'{text}' not on screen:\n{screen}"))
}

fn sorted_by_sku(s: &Session) -> bool {
    at(s, "B-120") < at(s, "H-450") && at(s, "H-450") < at(s, "N-060") && at(s, "N-060") < at(s, "W-310")
}

#[test]
fn a_key_bound_from_mx_runs_at_once() {
    let mut s = session();
    assert!(!sorted_by_sku(&s), "the export starts unsorted");
    mx(&mut s.h, "keymap bind csv x sort");
    keys(&mut s.h, "x");
    assert!(sorted_by_sku(&s), "x sorts now:\n{}", s.h.screen_text());
}

#[test]
fn an_unbound_key_does_nothing_and_the_others_still_work() {
    let mut s = session();
    mx(&mut s.h, "keymap unbind csv s");
    keys(&mut s.h, "s");
    assert!(!sorted_by_sku(&s), "s no longer sorts:\n{}", s.h.screen_text());
    mx(&mut s.h, "keymap bind csv S sort");
    keys(&mut s.h, "S");
    assert!(sorted_by_sku(&s), "S sorts:\n{}", s.h.screen_text());
}

#[test]
fn bad_bindings_are_refused_with_the_reason() {
    let mut s = session();
    mx(&mut s.h, "keymap bind csv x sideways");
    assert!(ring_has(
        &s.h,
        &["keymap bind csv x", "'sideways' is not an action of 'csv'"]
    ));
    mx(&mut s.h, "keymap bind csv Hyper-x sort");
    assert!(ring_has(&s.h, &["bad key 'Hyper-x'"]));
    mx(&mut s.h, "keymap bind spreadsheet x sort");
    assert!(ring_has(&s.h, &["unknown binding class 'spreadsheet'", "csv"]));
    mx(&mut s.h, "keymap unbind csv Q");
    assert!(ring_has(&s.h, &["'Q' is not bound"]));
    keys(&mut s.h, "x");
    assert!(!sorted_by_sku(&s), "a refused binding runs nothing");
}

#[test]
fn the_help_lists_the_live_bindings() {
    let mut s = session();
    mx(&mut s.h, "keymap bind csv x sort");
    mx(&mut s.h, "keymap unbind csv u");
    mx(&mut s.h, "help csv");
    let screen = s.h.screen_text();
    assert!(
        screen.contains("s, x") && screen.contains("sort — Sort by the current column"),
        "{screen}"
    );
    assert!(
        !screen.contains("undo — Undo the last change"),
        "unbound u is gone:\n{screen}"
    );
}
