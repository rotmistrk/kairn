//! Tab lifecycle on a realistic project: open, close, reopen, alternate path
//! spellings, eviction, titles. Every assertion checks real tabs (title + the
//! file the view actually holds).

mod fixtures;
mod helpers;

use fixtures::tabs::{
    activate, assert_titles_match_views, center_panel, center_tabs, close_active, desktop, edit, open, open_many,
    tabs_for,
};
use fixtures::{marker, realistic_project, CSV_FILE, JSON_FILE};
use helpers::TestHarness;
use kairn::open_files::active_file;

const WORKING_SET: &[&str] = &[
    "src/main.rs",
    "src/a/mod.rs",
    "src/b/mod.rs",
    CSV_FILE,
    "src/handler/open.rs",
    "README.md",
];

fn harness(root: &std::path::Path) -> TestHarness {
    let mut h = TestHarness::new(root);
    h.run_cycles(2);
    h
}

// ─── duplicates ─────────────────────────────────────────────────────────────

#[test]
fn reopening_a_closed_file_twice_gives_one_tab() {
    let (_dir, root) = realistic_project();
    let mut h = harness(&root);
    open_many(&mut h, &root, WORKING_SET);
    let target = root.join("src/handler/open.rs");

    let idx = center_tabs(&mut h)
        .iter()
        .position(|t| t.path.as_deref() == Some(target.as_path()))
        .unwrap_or_else(|| panic!("target is open"));
    activate(&mut h, idx);
    close_active(&mut h);
    assert_eq!(tabs_for(&center_tabs(&mut h), &target), 0, "closed");

    open(&mut h, &target);
    open(&mut h, &target);
    open(&mut h, &target);

    let tabs = center_tabs(&mut h);
    assert_eq!(tabs_for(&tabs, &target), 1, "one tab per file: {tabs:#?}");
    assert_eq!(tabs.len(), WORKING_SET.len(), "no extra tabs: {tabs:#?}");
}

#[test]
fn close_and_reopen_every_file_in_a_loop_never_duplicates() {
    let (_dir, root) = realistic_project();
    let mut h = harness(&root);
    open_many(&mut h, &root, WORKING_SET);

    for round in 0..3 {
        for rel in WORKING_SET {
            let file = root.join(rel);
            open(&mut h, &file); // focuses it
            close_active(&mut h);
            open(&mut h, &file);
            open(&mut h, &file);
            let tabs = center_tabs(&mut h);
            assert_eq!(tabs_for(&tabs, &file), 1, "round {round}, {rel}: {tabs:#?}");
        }
    }
    assert_eq!(center_tabs(&mut h).len(), WORKING_SET.len());
}

#[test]
fn alternate_path_spellings_open_one_tab() {
    let (_dir, root) = realistic_project();
    let target = root.join("src/handler/open.rs");
    std::os::unix::fs::symlink(&target, root.join("open_link.rs")).unwrap_or_else(|e| panic!("symlink: {e}"));
    let mut h = harness(&root);

    open(&mut h, &target);
    open(&mut h, &root.join("src/./handler/open.rs"));
    open(&mut h, &root.join("src/a/../handler/open.rs"));
    open(&mut h, &root.join("open_link.rs"));
    edit(&mut h, "src/handler/open.rs");
    edit(&mut h, "./src/handler/open.rs");
    edit(&mut h, "src/b/../handler/./open.rs");

    let tabs = center_tabs(&mut h);
    assert_eq!(
        tabs_for(&tabs, &target),
        1,
        "one tab for one file, whatever the spelling: {tabs:#?}"
    );
}

#[test]
fn csv_and_json_open_twice_give_one_tab_each() {
    let (_dir, root) = realistic_project();
    let mut h = harness(&root);
    for _ in 0..3 {
        open(&mut h, &root.join(CSV_FILE));
        open(&mut h, &root.join(JSON_FILE));
        edit(&mut h, CSV_FILE);
        edit(&mut h, JSON_FILE);
    }
    let tabs = center_tabs(&mut h);
    assert_eq!(tabs_for(&tabs, &root.join(CSV_FILE)), 1, "{tabs:#?}");
    assert_eq!(tabs_for(&tabs, &root.join(JSON_FILE)), 1, "{tabs:#?}");
}

// ─── titles stay on their views ─────────────────────────────────────────────

#[test]
fn titles_match_views_with_non_editor_tab_before_editors() {
    let (_dir, root) = realistic_project();
    let mut h = harness(&root);
    // CSV view sits before editor tabs: titles must not shift onto it.
    open_many(
        &mut h,
        &root,
        &[CSV_FILE, "src/a/mod.rs", "src/b/mod.rs", "src/main.rs"],
    );
    assert_titles_match_views(&mut h, &root);
}

#[test]
fn titles_match_views_when_opened_with_edit_command() {
    let (_dir, root) = realistic_project();
    let mut h = harness(&root);
    // :edit syncs titles immediately (not on the next tick).
    for rel in [
        CSV_FILE,
        JSON_FILE,
        "src/a/mod.rs",
        "src/b/mod.rs",
        "src/handler/open.rs",
    ] {
        edit(&mut h, rel);
        assert_titles_match_views(&mut h, &root);
    }
}

#[test]
fn closing_middle_active_tab_keeps_titles_and_shows_the_active_file() {
    let (_dir, root) = realistic_project();
    let mut h = harness(&root);
    open_many(&mut h, &root, WORKING_SET);

    activate(&mut h, 2);
    close_active(&mut h);
    assert_titles_match_views(&mut h, &root);

    // The screen must show the file whose title is active.
    let active = center_panel(&mut h).active_index();
    let tab = center_tabs(&mut h)[active].clone();
    let path = tab
        .path
        .clone()
        .unwrap_or_else(|| panic!("active tab holds a file: {tab:?}"));
    let rel = path.strip_prefix(&root).unwrap_or(&path).to_string_lossy().to_string();
    assert!(
        rel.ends_with(".csv") || h.content_contains(&marker(&rel)),
        "active title {:?} but screen shows another file:\n{}",
        tab.title,
        h.screen_text()
    );
}

#[test]
fn eviction_of_background_tab_keeps_the_new_file_active() {
    let (_dir, root) = realistic_project();
    let mut h = harness(&root);
    h.state.settings_mut().set_max_tabs(4);
    open_many(
        &mut h,
        &root,
        &[
            "src/main.rs",
            "src/lib.rs",
            "src/handler/open.rs",
            "src/handler/close.rs",
        ],
    );

    // Fifth file evicts the least recently used tab (a background tab).
    let newest = "README.md";
    open(&mut h, &root.join(newest));

    let tabs = center_tabs(&mut h);
    let active = center_panel(&mut h).active_index();
    assert_eq!(tabs.len(), 4, "{tabs:#?}");
    assert_eq!(
        tabs[active].path.as_deref(),
        Some(root.join(newest).as_path()),
        "{tabs:#?}"
    );
    assert!(h.content_contains(&marker(newest)), "screen:\n{}", h.screen_text());
    assert_titles_match_views(&mut h, &root);
}

// ─── active file (used by :test-file and LSP rename/format/code action) ─────

#[test]
fn active_file_is_the_tab_in_view_not_the_last_opened() {
    let (_dir, root) = realistic_project();
    let mut h = harness(&root);
    open_many(&mut h, &root, &["src/main.rs", "src/lib.rs", "src/handler/open.rs"]);

    // Switch back to main.rs; open.rs is still the most recently opened.
    open(&mut h, &root.join("src/main.rs"));

    assert_eq!(active_file(desktop(&mut h)), Some(root.join("src/main.rs")));
    assert!(
        h.content_contains(&marker("src/main.rs")),
        "screen:\n{}",
        h.screen_text()
    );
}
