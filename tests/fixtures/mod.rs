//! Realistic project fixture shared by behavioral tests.
//!
//! Content mirrors what kairn edits day to day: Rust sources of a few hundred
//! lines with mixed line lengths, Markdown docs, a CSV with 120 rows, a JSON
//! config, and two files with the same name in different directories (forces
//! tab title disambiguation). Each file's first line is a unique marker, so a
//! test can tell from the screen which file is displayed.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

pub mod agent_tabs;
pub mod diagrams;
pub mod keymap;
pub mod keys;
pub mod md_tables;
pub mod paging;
pub mod plans;
pub mod runbook;
pub mod screen;
pub mod session;
pub mod table_edit;
pub mod tabs;
pub mod terminal;

/// Files created by [`realistic_project`], relative to the project root.
pub const RUST_FILES: &[&str] = &[
    "src/main.rs",
    "src/lib.rs",
    "src/handler/open.rs",
    "src/handler/close.rs",
    "src/a/mod.rs",
    "src/b/mod.rs",
];
pub const MD_FILES: &[&str] = &["README.md", "docs/guide.md"];
pub const CSV_FILE: &str = "data/users.csv";
pub const JSON_FILE: &str = "config/settings.json";

/// Marker on the first line of every generated file.
pub fn marker(rel: &str) -> String {
    format!("MARKER {rel}")
}

/// Create the realistic project in a fresh temp dir. The dir is canonicalized
/// so paths compare equal to what kairn stores (macOS /var -> /private/var).
pub fn realistic_project() -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    for (i, rel) in RUST_FILES.iter().enumerate() {
        write(&root, rel, &rust_source(rel, 220 + i * 37));
    }
    for (i, rel) in MD_FILES.iter().enumerate() {
        write(&root, rel, &markdown_doc(rel, 160 + i * 45));
    }
    write(&root, CSV_FILE, &csv_table(120));
    write(&root, JSON_FILE, &json_config());
    (dir, root)
}

fn write(root: &Path, rel: &str, content: &str) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir {rel}: {e}"));
    }
    fs::write(&full, content).unwrap_or_else(|e| panic!("write {rel}: {e}"));
}

/// Plausible Rust: doc comments, structs, impls, match arms, long and short
/// lines, blank lines.
pub fn rust_source(rel: &str, lines: usize) -> String {
    let mut out = format!(
        "// {}\n//! Module {rel}.\n\nuse std::collections::HashMap;\n\n",
        marker(rel)
    );
    let mut n = 0;
    while out.lines().count() < lines {
        n += 1;
        out.push_str(&format!(
            "/// Handles case {n}: validates input, updates the registry, and reports \
             errors to the message ring.\n\
             pub fn handle_case_{n}(registry: &mut HashMap<String, usize>, key: &str) -> Result<usize, String> {{\n\
             \x20   let entry = registry.entry(key.to_string()).or_insert(0);\n\
             \x20   *entry += {n};\n\
             \x20   match *entry {{\n\
             \x20       0 => Err(format!(\"case {n}: empty entry for {{key}}\")),\n\
             \x20       v if v > 1000 => Err(\"overflow\".to_string()),\n\
             \x20       v => Ok(v),\n\
             \x20   }}\n\
             }}\n\n"
        ));
    }
    out
}

/// Plausible Markdown: headings, paragraphs of varying length, lists, code.
pub fn markdown_doc(rel: &str, lines: usize) -> String {
    let mut out = format!("<!-- {} -->\n# {rel}\n\n", marker(rel));
    let mut n = 0;
    while out.lines().count() < lines {
        n += 1;
        out.push_str(&format!(
            "## Section {n}\n\n\
             This section explains step {n} of the workflow. Open the file tree with F2, \
             select a file, and press Enter to open it in the center panel. Long lines \
             like this one wrap in the editor.\n\
             Short line.\n\n\
             - item {n}.1 with `inline code`\n\
             - item {n}.2\n  - nested item\n\n\
             ```rust\nfn step_{n}() -> u32 {{ {n} }}\n```\n\n"
        ));
    }
    out
}

pub fn csv_table(rows: usize) -> String {
    let mut out = "id,name,email,age,score\n".to_string();
    for i in 1..=rows {
        out.push_str(&format!(
            "{i},user{i},user{i}@example.com,{},{}\n",
            18 + i % 60,
            (i * 37) % 1000
        ));
    }
    out
}

pub fn json_config() -> String {
    let mut entries = Vec::new();
    for i in 0..40 {
        entries.push(format!(
            "    \"key_{i}\": {{ \"enabled\": {}, \"limit\": {} }}",
            i % 2 == 0,
            i * 10
        ));
    }
    format!("{{\n{}\n}}\n", entries.join(",\n"))
}
