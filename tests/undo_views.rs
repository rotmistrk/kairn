//! `:undo` / `:redo` (and `:u` / `:red`) work in every document mode:
//! editor, CSV table, JSON tree. The table also has u / Ctrl-R like the tree.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};

use fixtures::paging::tokens;
use fixtures::tabs::open;
use helpers::TestHarness;
use txv_core::event::{KeyCode, KeyMod};

fn project_with(rel: &str, content: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    std::fs::write(&full, content).unwrap_or_else(|e| panic!("write: {e}"));
    (dir, root)
}

fn open_focused(root: &Path, rel: &str) -> TestHarness {
    let mut h = TestHarness::with_size(root, 120, 40);
    h.run_cycles(2);
    open(&mut h, &root.join(rel));
    key(&mut h, KeyCode::F(3), KeyMod::default());
    h
}

fn key(h: &mut TestHarness, code: KeyCode, mods: KeyMod) {
    h.inject_key(code, mods);
    h.run_cycles(2);
}

fn keys(h: &mut TestHarness, text: &str) {
    for ch in text.chars() {
        key(h, KeyCode::Char(ch), KeyMod::default());
    }
}

/// `:cmd` typed in the focused view (editor ex line, or the command line
/// that `:` opens in table and tree modes).
fn colon(h: &mut TestHarness, cmd: &str) {
    key(h, KeyCode::Char(':'), KeyMod::default());
    h.inject_str(cmd);
    key(h, KeyCode::Enter, KeyMod::default());
    h.run_cycles(2);
}

/// Release notes: headings, paragraphs and list items, each with a token.
fn release_notes(items: &[String]) -> String {
    items
        .iter()
        .enumerate()
        .map(|(i, t)| match i % 4 {
            0 => format!("## {t}: release notes"),
            1 => format!("The {t} release fixes paging in every list and makes grep stoppable from its tab."),
            2 => format!("- {t} migration step"),
            _ => String::new(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn editor_ex_undo_and_redo() {
    let items = tokens("rel", 120);
    let (_dir, root) = project_with("docs/CHANGES.md", &release_notes(&items));
    let mut h = open_focused(&root, "docs/CHANGES.md");
    // Line 9 is "## rel-0008: release notes".
    keys(&mut h, "9G");
    keys(&mut h, "dd");
    assert!(!h.content_contains("rel-0008"), "line deleted:\n{}", h.screen_text());
    colon(&mut h, "undo");
    assert!(
        h.content_contains("## rel-0008: release notes"),
        ":undo restores:\n{}",
        h.screen_text()
    );
    colon(&mut h, "redo");
    assert!(
        !h.content_contains("rel-0008"),
        ":redo deletes again:\n{}",
        h.screen_text()
    );
    colon(&mut h, "u");
    assert!(
        h.content_contains("## rel-0008: release notes"),
        ":u restores:\n{}",
        h.screen_text()
    );
    colon(&mut h, "red");
    assert!(
        !h.content_contains("rel-0008"),
        ":red deletes again:\n{}",
        h.screen_text()
    );
}

fn users_csv(items: &[String]) -> String {
    let mut csv = String::from("id,name,email,plan,seats\n");
    for (i, t) in items.iter().enumerate() {
        let plan = ["free", "team", "enterprise"][i % 3];
        csv.push_str(&format!("{i},{t},{t}@example.com,{plan},{}\n", 1 + (i * 7) % 50));
    }
    csv
}

/// Edit the name cell of the 4th data row to `name`.
fn rename_fourth_user(h: &mut TestHarness, name: &str) {
    keys(h, "jjjl");
    key(h, KeyCode::Enter, KeyMod::default());
    h.inject_str(name);
    key(h, KeyCode::Enter, KeyMod::default());
}

#[test]
fn table_u_and_ctrl_r_undo_and_redo_a_cell_edit() {
    let items = tokens("acct", 200);
    let (_dir, root) = project_with("data/accounts.csv", &users_csv(&items));
    let mut h = open_focused(&root, "data/accounts.csv");
    rename_fourth_user(&mut h, "renamed-billing-account");
    // The name column widens to fit the edited value.
    assert!(h.contains("│renamed-billing-account│"), "{}", h.screen_text());
    assert!(!h.contains("│acct-0003│"), "{}", h.screen_text());
    key(&mut h, KeyCode::Char('u'), KeyMod::default());
    assert!(
        h.contains("acct-0003") && !h.contains("renamed-billing-account"),
        "u restores:\n{}",
        h.screen_text()
    );
    key(&mut h, KeyCode::Char('r'), KeyMod::CTRL);
    assert!(
        h.contains("renamed-billing-account"),
        "Ctrl-R redoes:\n{}",
        h.screen_text()
    );
}

#[test]
fn table_colon_undo_restores_deleted_rows() {
    let items = tokens("acct", 200);
    let (_dir, root) = project_with("data/accounts.csv", &users_csv(&items));
    let mut h = open_focused(&root, "data/accounts.csv");
    keys(&mut h, "jj");
    key(&mut h, KeyCode::Char('d'), KeyMod::default());
    key(&mut h, KeyCode::Char('y'), KeyMod::default());
    assert!(!h.contains("acct-0002"), "row deleted:\n{}", h.screen_text());
    colon(&mut h, "undo");
    assert!(
        h.contains("acct-0002@example.com"),
        ":undo restores the row:\n{}",
        h.screen_text()
    );
    colon(&mut h, "redo");
    assert!(!h.contains("acct-0002"), ":redo deletes it again:\n{}", h.screen_text());
}

#[test]
fn tree_colon_undo_and_redo() {
    let items = tokens("svc", 60);
    let body: Vec<String> = items
        .iter()
        .enumerate()
        .map(|(i, t)| {
            format!(
                "  \"{t}\": {{ \"replicas\": {}, \"public\": {} }}",
                1 + i % 5,
                i % 2 == 0
            )
        })
        .collect();
    let (_dir, root) = project_with("deploy/services.json", &format!("{{\n{}\n}}\n", body.join(",\n")));
    let mut h = open_focused(&root, "deploy/services.json");
    assert!(h.contains("svc-0001"), "{}", h.screen_text());
    // Rows: root, svc-0000, its replicas and public, then svc-0001.
    keys(&mut h, "jjjj");
    key(&mut h, KeyCode::Char('d'), KeyMod::default());
    assert!(!h.contains("svc-0001"), "key deleted:\n{}", h.screen_text());
    colon(&mut h, "undo");
    assert!(h.contains("svc-0001"), ":undo restores:\n{}", h.screen_text());
    colon(&mut h, "redo");
    assert!(!h.contains("svc-0001"), ":redo deletes again:\n{}", h.screen_text());
}

/// Undo depth is bounded by memory, not by a step count: a 200-row table
/// takes a few kilobytes per snapshot, so 60 deletions are all undoable
/// (the old 50-step cap left the first 10 deleted).
#[test]
fn table_undoes_more_than_fifty_changes() {
    let items = tokens("acct", 200);
    let (_dir, root) = project_with("data/accounts.csv", &users_csv(&items));
    let mut h = open_focused(&root, "data/accounts.csv");
    for _ in 0..60 {
        key(&mut h, KeyCode::Char('d'), KeyMod::default());
        key(&mut h, KeyCode::Char('y'), KeyMod::default());
    }
    assert!(
        !h.contains("acct-0059@") && h.contains("acct-0060@example.com"),
        "60 rows deleted:\n{}",
        h.screen_text()
    );
    for _ in 0..60 {
        key(&mut h, KeyCode::Char('u'), KeyMod::default());
    }
    assert!(
        h.contains("acct-0000@example.com") && h.contains("acct-0001@example.com"),
        "all 60 deletions undone:\n{}",
        h.screen_text()
    );
}

/// `undo.memory-mb 0` keeps only the newest step: the views take their undo
/// budget from the settings.
#[test]
fn table_undo_budget_comes_from_the_settings() {
    let items = tokens("acct", 200);
    let (_dir, root) = project_with("data/accounts.csv", &users_csv(&items));
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.state.settings_mut().set_undo_memory_mb(0);
    h.run_cycles(2);
    open(&mut h, &root.join("data/accounts.csv"));
    key(&mut h, KeyCode::F(3), KeyMod::default());
    for _ in 0..3 {
        key(&mut h, KeyCode::Char('d'), KeyMod::default());
        key(&mut h, KeyCode::Char('y'), KeyMod::default());
    }
    for _ in 0..3 {
        key(&mut h, KeyCode::Char('u'), KeyMod::default());
    }
    assert!(
        h.contains("acct-0002@example.com") && !h.contains("acct-0001@") && !h.contains("acct-0000@"),
        "only the last deletion is undone:\n{}",
        h.screen_text()
    );
}
