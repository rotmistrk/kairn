// Marker for mcp-lint: #[cfg(test)]
//! `:fmt` on Markdown tables, driven by keys in a real editor tab on a
//! 400-line runbook with 24 tables (and look-alikes in code, quotes and
//! lists that must not change).

mod fixtures;
mod helpers;

use std::fs;
use std::path::{Path, PathBuf};

use fixtures::keys::{colon, escape, goto_line, keys};
use fixtures::runbook::{runbook, CAPACITY, CAPACITY_ALIGNED};
use fixtures::tabs::open;
use helpers::TestHarness;
use txv_core::event::{KeyCode, KeyMod};

const SECTIONS: usize = 12;

struct Session {
    _dir: tempfile::TempDir,
    file: PathBuf,
    h: TestHarness,
}

fn session_with(name: &str, content: &str) -> Session {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    let file = root.join("docs").join(name);
    fs::create_dir_all(file.parent().unwrap_or(&root)).unwrap_or_else(|e| panic!("mkdir: {e}"));
    fs::write(&file, content).unwrap_or_else(|e| panic!("write: {e}"));
    let mut h = TestHarness::with_size(&root, 140, 40);
    h.run_cycles(2);
    open(&mut h, &file);
    h.inject_key(KeyCode::F(3), KeyMod::default());
    h.run_cycles(2);
    Session { _dir: dir, file, h }
}

fn session() -> (Session, String) {
    let doc = runbook(SECTIONS);
    (session_with("runbook.md", &doc), doc)
}

fn saved(s: &mut Session) -> String {
    colon(&mut s.h, "w");
    read(&s.file)
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// 1-based line numbers of the capacity tables' header lines.
fn capacity_headers(doc: &str) -> Vec<usize> {
    let lines = doc.lines().enumerate();
    lines
        .filter(|(_, l)| l.starts_with("| service"))
        .map(|(i, _)| i + 1)
        .collect()
}

fn status_line(s: &Session) -> String {
    s.h.row(39)
}

#[test]
fn fmt_aligns_the_table_under_the_cursor_and_nothing_else() {
    let (mut s, doc) = session();
    let headers = capacity_headers(&doc);
    assert_eq!(headers.len(), SECTIONS);
    let at = headers[6];
    goto_line(&mut s.h, at + 3);
    colon(&mut s.h, "fmt");
    let status = status_line(&s);

    let out = saved(&mut s);
    let (before, after): (Vec<&str>, Vec<&str>) = (doc.lines().collect(), out.lines().collect());
    assert_eq!(before.len(), after.len(), "line count kept");
    let want: Vec<&str> = CAPACITY_ALIGNED.lines().collect();
    assert_eq!(
        &after[at - 1..at - 1 + want.len()],
        want.as_slice(),
        "the table is aligned"
    );
    for (i, (b, a)) in before.iter().zip(&after).enumerate() {
        if !(at - 1..at - 1 + want.len()).contains(&i) {
            assert_eq!(b, a, "line {} outside the table changed", i + 1);
        }
    }
    assert!(status.contains("Formatted 1 table"), "{status}");
}

#[test]
fn fmt_all_aligns_every_table_but_not_code_quotes_or_lists() {
    let (mut s, doc) = session();
    colon(&mut s.h, "fmt all");
    let status = status_line(&s);
    let out = saved(&mut s);
    assert_eq!(
        out.matches("| ------------- | -------- |").count(),
        SECTIONS,
        "capacity tables"
    );
    assert!(
        out.contains("| :----- | :--------: | ------: | ----- |"),
        "locale tables"
    );
    for untouched in [
        "> | quoted | table |",
        "| not | a | table |",
        "    | indented | code |",
        "- verify the `latency | p99` panel",
    ] {
        assert_eq!(
            out.matches(untouched).count(),
            SECTIONS,
            "{untouched} must stay as it was"
        );
        assert_eq!(doc.matches(untouched).count(), SECTIONS);
    }
    assert!(status.contains("Formatted 24 tables"), "{status}");
}

#[test]
fn fmt_is_one_undo_step_and_a_second_fmt_changes_nothing() {
    let (mut s, doc) = session();
    colon(&mut s.h, "fmt all");
    let once = saved(&mut s);
    assert_ne!(once, doc, "the first :fmt changed the tables");
    colon(&mut s.h, "fmt all");
    assert_eq!(saved(&mut s), once, "formatting twice equals once");
    colon(&mut s.h, "undo");
    assert_eq!(saved(&mut s), doc, "one undo restores every table");
    colon(&mut s.h, "redo");
    assert_eq!(saved(&mut s), once, "redo formats them again");
}

#[test]
fn cursor_stays_on_the_same_character() {
    let (mut s, doc) = session();
    let at = capacity_headers(&doc)[2];
    // The search row: move onto the `$` of "$380", format, insert a marker.
    goto_line(&mut s.h, at + 3);
    keys(&mut s.h, "0f$");
    colon(&mut s.h, "fmt");
    keys(&mut s.h, "iX");
    escape(&mut s.h);
    let out = saved(&mut s);
    let row = out.lines().nth(at + 2).unwrap_or_default();
    assert!(
        row.contains("|         X$380 |"),
        "formatted, and the marker is right before the same `$`: {row}"
    );
    assert_eq!(
        out.matches('X').count(),
        doc.matches('X').count() + 1,
        "exactly one marker"
    );
}

#[test]
fn outside_a_table_fmt_says_so_and_changes_nothing() {
    let (mut s, doc) = session();
    goto_line(&mut s.h, 1);
    colon(&mut s.h, "fmt");
    assert!(status_line(&s).contains("not in a table"), "{}", status_line(&s));
    assert_eq!(saved(&mut s), doc);
}

#[test]
fn long_rows_widen_the_table_and_the_status_bar_names_the_line() {
    let table = "| step | owner |\n|---|---|\n| drain | sre |\n| shift | sre | 5% |\n";
    let doc = format!("# Rollout\n\nSteps for the canary.\n\n{table}\nDone.\n");
    let mut s = session_with("steps.md", &doc);
    goto_line(&mut s.h, 5);
    colon(&mut s.h, "fmt");
    assert!(status_line(&s).contains("line 8"), "{}", status_line(&s));
    let out = saved(&mut s);
    assert!(out.contains("| shift | sre   | 5%  |"), "{out}");
}

#[test]
fn tables_with_crlf_endings_keep_them() {
    let doc = format!("# Capacity\r\n\r\n{}\r\n", CAPACITY.replace('\n', "\r\n"));
    let mut s = session_with("capacity.md", &doc);
    goto_line(&mut s.h, 4);
    colon(&mut s.h, "fmt");
    let out = saved(&mut s);
    assert_eq!(
        out,
        format!("# Capacity\r\n\r\n{}\r\n", CAPACITY_ALIGNED.replace('\n', "\r\n"))
    );
}

#[test]
fn fmt_on_a_line_range_formats_only_the_tables_it_touches() {
    let (mut s, doc) = session();
    let headers = capacity_headers(&doc);
    // Visual-select from inside the 3rd capacity table into the 4th section's table.
    goto_line(&mut s.h, headers[2] + 2);
    keys(&mut s.h, "V");
    // Counts are ignored in visual mode, so extend the selection line by line.
    keys(&mut s.h, &"j".repeat(headers[3] - headers[2]));
    colon(&mut s.h, "fmt");
    let out = saved(&mut s);
    let lines: Vec<&str> = out.lines().collect();
    let aligned = |h: usize| lines[h - 1] == CAPACITY_ALIGNED.lines().next().unwrap_or_default();
    assert!(
        aligned(headers[2]) && aligned(headers[3]),
        "both selected capacity tables"
    );
    assert!(
        !aligned(headers[1]) && !aligned(headers[4]),
        "tables outside the selection untouched"
    );
    let locale = |n: usize| lines.iter().filter(|l| l.starts_with("| :----- |")).count() >= n;
    assert!(
        locale(1) && !locale(2),
        "only the locale table between them is formatted"
    );
}

#[test]
fn fmt_outside_markdown_keeps_working_as_before() {
    let json = "{\"services\":[{\"name\":\"billing-api\",\"replicas\":12}]}\n";
    let mut s = session_with("services.json", json);
    colon(&mut s.h, "fmt");
    let out = saved(&mut s);
    assert!(
        out.lines().count() > 5 && out.contains("  \"replicas\": 12"),
        "pretty-printed:\n{out}"
    );
    assert!(!status_line(&s).contains("table"), "{}", status_line(&s));
}

#[test]
fn bad_arguments_are_reported() {
    let (mut s, doc) = session();
    colon(&mut s.h, "fmt everything");
    assert!(status_line(&s).contains("Unknown argument"), "{}", status_line(&s));
    assert_eq!(saved(&mut s), doc);
}
