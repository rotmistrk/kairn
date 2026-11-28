// Marker for mcp-lint: #[cfg(test)]
//! The JSON tree view writes its file only on its own `:w`. Saving another
//! file used to make every open JSON tab rewrite (and reformat) its file.

mod fixtures;
mod helpers;

use std::fs;
use std::path::{Path, PathBuf};

use fixtures::paging::tokens;
use fixtures::tabs::open;
use helpers::TestHarness;
use txv_core::event::{KeyCode, KeyMod};

/// Compact one-line JSON, as tools write it: any re-serialization changes it.
fn services_json() -> String {
    let body: Vec<String> = tokens("svc", 60)
        .iter()
        .enumerate()
        .map(|(i, t)| format!("\"{t}\":{{\"replicas\":{},\"public\":{}}}", 1 + i % 5, i % 2 == 0))
        .collect();
    format!("{{{}}}\n", body.join(","))
}

fn release_notes() -> String {
    tokens("rel", 200)
        .iter()
        .map(|t| format!("- {t}: paging works in every list; grep can be stopped from its tab\n"))
        .collect()
}

fn project() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    for (rel, text) in [
        ("deploy/services.json", services_json()),
        ("docs/NOTES.md", release_notes()),
    ] {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap_or(&root)).unwrap_or_else(|e| panic!("mkdir: {e}"));
        fs::write(&path, text).unwrap_or_else(|e| panic!("write: {e}"));
    }
    (dir, root)
}

fn key(h: &mut TestHarness, code: KeyCode) {
    h.inject_key(code, KeyMod::default());
    h.run_cycles(2);
}

fn colon_w(h: &mut TestHarness) {
    key(h, KeyCode::Char(':'));
    h.inject_str("w");
    key(h, KeyCode::Enter);
    h.run_cycles(2);
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

#[test]
fn saving_another_file_leaves_an_open_json_file_alone() {
    let (_dir, root) = project();
    let json = root.join("deploy/services.json");
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    open(&mut h, &json);
    open(&mut h, &root.join("docs/NOTES.md"));
    key(&mut h, KeyCode::F(3));
    key(&mut h, KeyCode::Char('d'));
    key(&mut h, KeyCode::Char('d'));
    colon_w(&mut h);

    assert!(!read(&root.join("docs/NOTES.md")).contains("rel-0000"), "notes saved");
    assert_eq!(read(&json), services_json(), "the JSON tab must not rewrite its file");
}

#[test]
fn colon_w_in_the_tree_view_saves_its_edit() {
    let (_dir, root) = project();
    let json = root.join("deploy/services.json");
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    open(&mut h, &json);
    key(&mut h, KeyCode::F(3));
    // Rows: root, svc-0000, its replicas and public, then svc-0001.
    for _ in 0..4 {
        key(&mut h, KeyCode::Char('j'));
    }
    key(&mut h, KeyCode::Char('d'));
    assert_eq!(read(&json), services_json(), "nothing written before :w");
    colon_w(&mut h);

    let saved = read(&json);
    assert!(!saved.contains("svc-0001"), "deleted key gone from the file:\n{saved}");
    assert!(
        saved.contains("svc-0000") && saved.contains("svc-0059"),
        "other keys kept"
    );
}
