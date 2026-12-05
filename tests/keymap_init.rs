// Marker for mcp-lint: #[cfg(test)]
//! Bindings from the project's `.kairn/init.tcl`: they work from the start,
//! and a bad one is reported without stopping kairn.

mod fixtures;
mod helpers;

use fixtures::keymap::ring_has;
use fixtures::keys::key;
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};

fn start(init: &str) -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[
        (
            "orders.csv",
            "order,customer,total\n1001,Acme Tools,312.50\n1002,Birch & Co,88.10\n",
        ),
        (".kairn/init.tcl", init),
    ]);
    let mut h = TestHarness::with_size(dir.path(), 120, 30);
    h.run_cycles(2);
    (dir, h)
}

#[test]
fn bindings_from_init_tcl_work_from_the_start() {
    let (_dir, mut h) = start("# project keys\nkeymap bind global F9 {help csv}\n");
    key(&mut h, KeyCode::F(9), KeyMod::NONE);
    h.run_cycles(2);
    assert!(h.content_contains("CSV/TSV Table View"), "{}", h.screen_text());
}

#[test]
fn a_bad_binding_in_init_tcl_is_reported_and_kairn_starts() {
    let (_dir, mut h) = start("keymap bind global F9 nowhere-to-go\n");
    assert!(
        ring_has(&h, &["init.tcl", "'nowhere-to-go' is not an action of 'global'"]),
        "the error names the file and the reason"
    );
    key(&mut h, KeyCode::F(1), KeyMod::NONE);
    h.run_cycles(2);
    assert!(
        h.content_contains("Key bindings reference"),
        "kairn runs:\n{}",
        h.screen_text()
    );
}
