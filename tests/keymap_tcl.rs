// Marker for mcp-lint: #[cfg(test)]
//! Bindings that run Tcl: a proc, a braced script, `-tcl`; and the
//! `keymap list|actions|classes` queries.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, ring_has};
use fixtures::keys::key;
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};

fn harness(dir: &tempfile::TempDir) -> TestHarness {
    let mut h = TestHarness::with_size(dir.path(), 120, 30);
    h.run_cycles(2);
    h
}

fn project() -> tempfile::TempDir {
    temp_project(&[("notes.md", "# Stand-up\n\n- ship the picking report\n")])
}

#[test]
fn a_key_runs_a_tcl_proc() {
    let dir = project();
    let mut h = harness(&dir);
    mx(&mut h, "proc stock-alert {} { view status \"reorder bolts M6\" }");
    mx(&mut h, "keymap bind global F9 stock-alert");
    key(&mut h, KeyCode::F(9), KeyMod::NONE);
    h.run_cycles(2);
    assert!(ring_has(&h, &["reorder bolts M6"]), "the proc ran");
}

#[test]
fn a_braced_script_and_tcl_first_resolution() {
    let dir = project();
    let mut h = harness(&dir);
    mx(&mut h, "proc help {} { view status \"tcl help proc\" }");
    mx(&mut h, "keymap bind -tcl global F8 help");
    mx(&mut h, "keymap bind global F7 { view status \"from a script\" }");
    key(&mut h, KeyCode::F(8), KeyMod::NONE);
    key(&mut h, KeyCode::F(7), KeyMod::NONE);
    h.run_cycles(2);
    assert!(ring_has(&h, &["tcl help proc"]), "-tcl runs the proc, not :help");
    assert!(ring_has(&h, &["from a script"]));
}

#[test]
fn binding_an_undefined_proc_is_refused() {
    let dir = project();
    let mut h = harness(&dir);
    mx(&mut h, "keymap bind -tcl global F9 not-defined-yet");
    assert!(ring_has(&h, &["no Tcl command or proc 'not-defined-yet'"]));
    mx(&mut h, "keymap bind global F9 not-defined-yet");
    assert!(ring_has(&h, &["'not-defined-yet' is not an action of 'global'"]));
}

#[test]
fn the_queries_report_the_live_state() {
    let dir = project();
    let mut h = harness(&dir);
    mx(&mut h, "keymap classes");
    assert!(ring_has(&h, &["global", "csv", "tree"]));
    mx(&mut h, "keymap bind csv x sort");
    mx(&mut h, "keymap list csv");
    assert!(ring_has(&h, &["{s sort}", "{x sort}"]));
    mx(&mut h, "keymap actions tree");
    assert!(ring_has(&h, &["new-file", "Expand a directory"]));
}
