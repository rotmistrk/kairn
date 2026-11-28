// Marker for mcp-lint: #[cfg(test)]
//! Markdown pipe tables drawn with frames (display only: the file keeps one
//! line per row), and the commands and settings that switch the drawing.

mod fixtures;
mod helpers;

use fixtures::keys::{colon, goto_line};
use fixtures::md_tables::line_of;
use fixtures::runbook::runbook;
use fixtures::screen::{cursor_line, framed_table};
use fixtures::session::{open_session, open_session_with};

#[test]
fn tables_are_drawn_with_frames_and_the_file_is_unchanged() {
    let doc = runbook(12);
    let mut s = open_session("runbook.md", &doc, 140, 40);
    goto_line(&mut s.h, line_of(&doc, "| service") + 3);
    let table = framed_table(&s.h);
    assert_eq!(
        table.len(),
        3 + 4 + 1,
        "top, header, separator, 4 rows, bottom: {table:#?}"
    );
    assert!(table[0].starts_with('┌') && table[0].ends_with('┐'));
    assert!(table[1].starts_with("│ service"), "{}", table[1]);
    assert!(table[2].starts_with('├') && table[2].ends_with('┤'));
    assert!(table[7].starts_with('└') && table[7].ends_with('┘'));
    assert!(table[3].contains("billing-api") && table[3].contains("$1,200"));
    assert!(
        !s.h.contains("|---|---|---|---|---|"),
        "the raw delimiter row is not shown"
    );
    assert_eq!(s.on_disk(), doc, "drawing a table never touches the file");
}

#[test]
fn the_raw_setting_shows_plain_text() {
    let doc = runbook(12);
    let mut s = open_session_with("runbook.md", &doc, 140, 40, |h| {
        h.state.settings_mut().editor_defaults_mut().set_md_tables(false);
    });
    goto_line(&mut s.h, line_of(&doc, "| service") + 2);
    assert!(s.h.contains("| service | replicas | monthly cost | p99 ms | owner |"));
    assert!(s.h.contains("|---|---|---|---|---|"));
    assert!(!s.h.contains('┌'.to_string().as_str()));
}

#[test]
fn md_tables_switches_a_tab_between_raw_and_rendered() {
    let doc = runbook(12);
    let mut s = open_session("runbook.md", &doc, 140, 40);
    let table_line = line_of(&doc, "| service") + 3;
    goto_line(&mut s.h, table_line);
    assert!(s.h.contains('┌'.to_string().as_str()), "drawn at first");

    colon(&mut s.h, "md-tables raw");
    assert!(s.h.contains("| service | replicas | monthly cost | p99 ms | owner |"));
    assert!(!s.h.contains('┌'.to_string().as_str()));
    assert!(s.h.row(39).contains("plain text"), "{}", s.h.row(39));
    assert_eq!(cursor_line(&s.h), table_line, "the cursor stays where it was");

    colon(&mut s.h, "md-tables");
    assert!(s.h.contains('┌'.to_string().as_str()), "no argument switches back");
    assert_eq!(cursor_line(&s.h), table_line);
    assert!(s.h.row(39).contains("frames"), "{}", s.h.row(39));

    colon(&mut s.h, "md-tables sideways");
    assert!(s.h.row(39).contains("Unknown argument"), "{}", s.h.row(39));
    assert!(s.h.contains('┌'.to_string().as_str()), "a bad argument changes nothing");
}

#[test]
fn md_tables_is_for_markdown_files_only() {
    // A text tab, and a JSON file (which opens as a tree, not an editor).
    for (name, text) in [
        ("notes.txt", "| a | b |\n|---|---|\n| 1 | 2 |\n"),
        ("config.json", "{\"a\": 1}\n"),
    ] {
        let mut s = open_session(name, text, 140, 40);
        colon(&mut s.h, "md-tables raw");
        assert!(s.h.row(39).contains("Markdown files only"), "{name}: {}", s.h.row(39));
        assert!(
            !s.h.contains('┌'.to_string().as_str()),
            "{name}: nothing is drawn as a table"
        );
    }
}
