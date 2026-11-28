// Marker for mcp-lint: #[cfg(test)]
//! CSV files whose column names sit in a `#` comment line: the table shows
//! them as the header, the comments are not rows, and saving keeps them.

mod fixtures;
mod helpers;

use std::fs;
use std::path::PathBuf;

use fixtures::tabs::open;
use helpers::TestHarness;
use txv_core::event::{KeyCode, KeyMod};

const PLANS: [&str; 3] = ["free", "team", "enterprise"];

/// An account export: two comment lines, the commented header, 200 rows.
fn accounts_export() -> String {
    let mut csv = String::from(
        "# Account export, generated 2024-07-01 by billing-sync v2.4\n\
         # Seats are billable seats at the end of the month\n\
         #account_id,owner_email,plan,seats,region\n",
    );
    for i in 0..200 {
        let region = ["us-east", "eu-west", "ap-south"][i % 3];
        csv.push_str(&format!(
            "acct-{i:04},owner{i}@example.com,{},{},{region}\n",
            PLANS[i % 3],
            1 + (i * 7) % 50
        ));
    }
    csv
}

fn project(content: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    fs::create_dir_all(root.join("data")).unwrap_or_else(|e| panic!("mkdir: {e}"));
    fs::write(root.join("data/accounts.csv"), content).unwrap_or_else(|e| panic!("write: {e}"));
    (dir, root)
}

fn key(h: &mut TestHarness, code: KeyCode) {
    h.inject_key(code, KeyMod::default());
    h.run_cycles(2);
}

#[test]
fn commented_header_names_the_columns_and_survives_save() {
    let original = accounts_export();
    let (_dir, root) = project(&original);
    let mut h = TestHarness::with_size(&root, 140, 40);
    h.run_cycles(2);
    open(&mut h, &root.join("data/accounts.csv"));
    key(&mut h, KeyCode::F(3));

    let screen = h.screen_text();
    assert!(
        screen.contains("account_id") && screen.contains("owner_email") && screen.contains("region"),
        "header from the # line:\n{screen}"
    );
    assert!(
        !screen.contains("billing-sync"),
        "comments are not table rows:\n{screen}"
    );
    assert!(screen.contains("acct-0000"), "first data row shown:\n{screen}");

    // Edit the seats of the first account, then save.
    for _ in 0..3 {
        key(&mut h, KeyCode::Char('l'));
    }
    key(&mut h, KeyCode::Enter);
    h.inject_str("12");
    key(&mut h, KeyCode::Enter);
    key(&mut h, KeyCode::Char(':'));
    h.inject_str("w");
    key(&mut h, KeyCode::Enter);
    h.run_cycles(2);

    let saved = fs::read_to_string(root.join("data/accounts.csv")).unwrap_or_else(|e| panic!("read: {e}"));
    let expected = original.replacen(
        "acct-0000,owner0@example.com,free,1,",
        "acct-0000,owner0@example.com,free,12,",
        1,
    );
    assert_ne!(expected, original, "fixture must contain the edited row");
    assert_eq!(
        saved, expected,
        "only the edited cell changes; comments and header line kept"
    );
}
