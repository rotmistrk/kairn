//! A file outside the project root (e.g. a dependency opened by LSP goto
//! definition) must stay one tab when it is opened again with the absolute
//! path session restore stores.

mod fixtures;
mod helpers;

use fixtures::tabs::{center_tabs, tabs_for};
use helpers::{temp_project, TestHarness};
use kairn::commands::{OpenFileRequest, CM_OPEN_FILE, CM_OPEN_FILE_FOCUS};

#[test]
fn external_file_reopened_with_session_path_is_one_tab() {
    let dir = temp_project(&[("src/main.rs", "fn main() {}\n")]);
    // A file outside the project root (simulates the cargo registry).
    let external_dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let ext_file = external_dir.path().join("style.rs");
    std::fs::write(&ext_file, "pub struct Style;\n").unwrap_or_else(|e| panic!("write: {e}"));

    let mut h = TestHarness::new(dir.path());
    h.run_cycles(2);

    // Goto definition opens it at a position.
    h.dispatch_command(
        CM_OPEN_FILE_FOCUS,
        Some(Box::new(OpenFileRequest::at(ext_file.clone(), 0, 0))),
    );
    h.run_cycles(3);
    assert!(h.content_contains("pub struct Style"));

    // Session restore stores external files by absolute path (not under root).
    h.dispatch_command(CM_OPEN_FILE, Some(Box::new(OpenFileRequest::new(ext_file.clone()))));
    h.run_cycles(3);

    let tabs = center_tabs(&mut h);
    assert_eq!(tabs_for(&tabs, &ext_file), 1, "{tabs:#?}");
}
