//! PgUp/PgDn in documents opened in the center panel: editor (Rust and
//! Markdown), CSV table mode, JSON tree mode. Several pages of realistic
//! content, mixed line lengths (some lines wrap).

mod fixtures;
mod helpers;

use std::path::Path;

use fixtures::paging::{assert_pages, tokens};
use fixtures::tabs::open;
use helpers::TestHarness;
use txv_core::event::{KeyCode, KeyMod};

fn project_with(rel: &str, content: &str) -> (tempfile::TempDir, std::path::PathBuf) {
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
    let mut h = TestHarness::with_size(root, 100, 30);
    h.run_cycles(2);
    open(&mut h, &root.join(rel));
    h.inject_key(KeyCode::F(3), KeyMod::default());
    h.run_cycles(2);
    h
}

/// Rust source: every line carries a token; every 7th line is long and wraps.
fn rust_source(items: &[String]) -> String {
    items
        .iter()
        .enumerate()
        .map(|(i, t)| match i % 7 {
            0 => format!(
                "    // {t}: validate the request, update the registry, report errors to the message ring, then return"
            ),
            3 => format!("    let v{i} = registry.get(\"{t}\").copied().unwrap_or_default();"),
            5 => format!("}} // {t}"),
            _ => format!("    x += {i}; // {t}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn markdown_doc(items: &[String]) -> String {
    items
        .iter()
        .enumerate()
        .map(|(i, t)| match i % 5 {
            0 => format!("## Section {t}"),
            1 => {
                format!("Paragraph {t} explains a workflow step: open the file tree with F2, pick a file, press Enter.")
            }
            2 => format!("- list item {t}"),
            _ => format!("Short {t}."),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn editor_pages_through_rust_source() {
    let items = tokens("row", 300);
    let (_dir, root) = project_with("src/handler.rs", &rust_source(&items));
    let mut h = open_focused(&root, "src/handler.rs");
    assert_pages(&mut h, &items, "editor (Rust)");
}

#[test]
fn editor_pages_through_markdown() {
    let items = tokens("para", 250);
    let (_dir, root) = project_with("docs/guide.md", &markdown_doc(&items));
    let mut h = open_focused(&root, "docs/guide.md");
    assert_pages(&mut h, &items, "editor (Markdown)");
}

#[test]
fn csv_table_mode_pages_through_rows() {
    let items = tokens("user", 200);
    let mut csv = String::from("id,name,email,age,score\n");
    for (i, t) in items.iter().enumerate() {
        csv.push_str(&format!(
            "{i},{t},{t}@example.com,{},{}\n",
            18 + i % 60,
            (i * 37) % 1000
        ));
    }
    let (_dir, root) = project_with("data/users.csv", &csv);
    let mut h = open_focused(&root, "data/users.csv");
    assert_pages(&mut h, &items, "CSV table mode");
}

#[test]
fn json_tree_mode_pages_through_keys() {
    let items = tokens("key", 150);
    let body: Vec<String> = items
        .iter()
        .enumerate()
        .map(|(i, t)| format!("  \"{t}\": {{ \"enabled\": {}, \"limit\": {} }}", i % 2 == 0, i * 10))
        .collect();
    let (_dir, root) = project_with("config/settings.json", &format!("{{\n{}\n}}\n", body.join(",\n")));
    let mut h = open_focused(&root, "config/settings.json");
    assert_pages(&mut h, &items, "JSON tree mode");
}
