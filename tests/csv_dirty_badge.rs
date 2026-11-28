//! An edited CSV table shows the unsaved-changes dot on its tab, like an
//! editor (the badge used to ignore table views).

mod fixtures;
mod helpers;

use fixtures::tabs::open;
use helpers::TestHarness;
use txv_core::event::{KeyCode, KeyMod};

fn key(h: &mut TestHarness, code: KeyCode) {
    h.inject_key(code, KeyMod::default());
    h.run_cycles(2);
}

#[test]
fn edited_table_tab_shows_unsaved_dot() {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    let csv = "id,name,plan,seats\n1,ada,team,5\n2,linus,free,1\n3,grace,enterprise,40\n";
    std::fs::write(root.join("accounts.csv"), csv).unwrap_or_else(|e| panic!("write: {e}"));
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    open(&mut h, &root.join("accounts.csv"));
    key(&mut h, KeyCode::F(3));
    assert!(!h.row(0).contains("accounts.csv •"), "clean: {}", h.row(0));
    key(&mut h, KeyCode::Char('l'));
    key(&mut h, KeyCode::Enter);
    h.inject_str("ada lovelace");
    key(&mut h, KeyCode::Enter);
    h.run_cycles(2);
    assert!(
        h.row(0).contains("accounts.csv •"),
        "edited table shows the dot: {}",
        h.row(0)
    );
}
