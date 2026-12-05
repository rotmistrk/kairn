// Marker for mcp-lint: #[cfg(test)]
//! The user's `init.tcl` runs in kairn's own interpreter: its procs and
//! key bindings are live, and a bad line is reported with its line number
//! while the lines after it still apply.

mod fixtures;
mod helpers;

use std::fs;

use fixtures::keymap::{ring_has, status_row};
use fixtures::keys::key;
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};

const H: u16 = 30;

const INIT: &str = "\
# kairn config of the east warehouse terminal
proc shift-report {} { view status \"night shift: 3 pallets short\" }
keymap bind global F9 shift-report
keymap bind global F8 no-such-action
set keys.zoom F7
";

fn start() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("orders.csv", "order,total\n1001,312.50\n")]);
    let config = dir.path().join("user-init.tcl");
    fs::write(&config, INIT).unwrap_or_else(|e| panic!("{e}"));
    let mut h = TestHarness::with_config(dir.path(), 120, H, &config);
    h.run_cycles(2);
    (dir, h)
}

#[test]
fn a_proc_bound_in_init_tcl_runs_from_the_key() {
    let (_dir, mut h) = start();
    key(&mut h, KeyCode::F(9), KeyMod::NONE);
    h.run_cycles(2);
    assert!(ring_has(&h, &["night shift: 3 pallets short"]));
}

#[test]
fn a_bad_line_is_reported_with_its_line_and_the_rest_applies() {
    let (_dir, h) = start();
    assert!(
        ring_has(
            &h,
            &["user-init.tcl:4:", "'no-such-action' is not an action of 'global'"]
        ),
        "the error names file and line"
    );
    let status = status_row(&h, H);
    assert!(status.contains("F7:Zoom"), "line 5 still applied: {status}");
}
