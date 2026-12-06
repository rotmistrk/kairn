// Marker for mcp-lint: #[cfg(test)]
//! `keymap prefix` and `keymap bind -label`: what the status bar will show
//! for keys, set with the keys; and the warning for a key that a global
//! binding takes first.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, ring_has};
use helpers::{temp_project, TestHarness};

fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("deploy.sh", "#!/bin/sh\nkubectl rollout restart deploy/picking\n")]);
    let mut h = TestHarness::with_size(dir.path(), 120, 30);
    h.run_cycles(2);
    (dir, h)
}

#[test]
fn a_label_is_kept_with_its_binding() {
    let (_dir, mut h) = harness();
    mx(&mut h, "keymap bind global F9 build -label {~%k~:Build}");
    mx(&mut h, "keymap list global");
    assert!(ring_has(&h, &["{F9 build ~%k~:Build}"]));
}

#[test]
fn a_prefix_is_declared_with_id_label_and_priority_or_refused() {
    let (_dir, mut h) = harness();
    mx(&mut h, "keymap prefix global C-w -id win -label {~%k~…} -priority 8");
    assert!(!ring_has(&h, &["keymap prefix"]), "declared without error");
    mx(&mut h, "keymap prefix tree M-f -id win");
    assert!(ring_has(&h, &["prefix id 'win' is taken by global C-w"]));
    mx(&mut h, "keymap prefix global C-y -label Yank");
    assert!(ring_has(&h, &["no binding of 'global' starts with 'C-y'"]));
    mx(&mut h, "keymap prefix global C-w -priority high");
    assert!(ring_has(&h, &["-priority wants a number, got 'high'"]));
    mx(&mut h, "keymap prefix global C-w -colour red");
    assert!(ring_has(&h, &["unknown option '-colour'"]));
}

#[test]
fn a_key_taken_by_a_global_binding_is_reported() {
    let (_dir, mut h) = harness();
    mx(&mut h, "keymap bind tree C-q collapse");
    h.run_cycles(2);
    assert!(ring_has(&h, &["C-q is a global key (quit)", "never reached"]));
}
