// Marker for mcp-lint: #[cfg(test)]
//! Building a table by typing it into a Markdown file: a header line that
//! starts with `|` and a delimiter line under it make a table at once, and
//! every line under it that starts with `|` is a row.

mod fixtures;
mod helpers;

use fixtures::keys::{escape, goto_line, key, keys};
use fixtures::screen::framed_table;
use fixtures::session::{open_session, Session};
use fixtures::table_edit::{cells, enter, saved_table};
use txv_core::event::{KeyCode, KeyMod};

const NOTES: &str = "# Capacity notes\n\nThe numbers below are for the eu region.\n\n## Fruit\n\nStock as of Monday.\n";

fn notes() -> Session {
    let mut s = open_session("stock.md", NOTES, 100, 30);
    keys(&mut s.h, "G");
    keys(&mut s.h, "o");
    s
}

fn type_line(s: &mut Session, text: &str) {
    s.h.inject_str(text);
    s.h.run_cycles(2);
}

fn drawn_rows(s: &Session) -> usize {
    framed_table(&s.h).iter().filter(|r| r.starts_with('│')).count()
}

#[test]
fn a_header_alone_is_text_and_the_delimiter_makes_it_a_table() {
    let mut s = notes();
    type_line(&mut s, "| fruit | crates |");
    assert!(framed_table(&s.h).is_empty(), "no table yet");
    assert!(s.h.screen_text().contains("| fruit | crates |"), "shown as typed");
    enter(&mut s);
    type_line(&mut s, "|---|");
    assert!(
        framed_table(&s.h).is_empty(),
        "one delimiter cell under two header cells is no table"
    );
    type_line(&mut s, "---:|");
    let table = framed_table(&s.h);
    assert!(
        !table.is_empty(),
        "the table is drawn as soon as the delimiter row is valid"
    );
    assert!(table.join("\n").contains("fruit") && table.join("\n").contains("crates"));
}

#[test]
fn lines_typed_under_the_delimiter_row_become_rows_without_splitting_columns() {
    let mut s = notes();
    type_line(&mut s, "| fruit | crates |");
    enter(&mut s);
    type_line(&mut s, "|---|---:|");
    enter(&mut s);
    type_line(&mut s, "| apples | 30 |");
    enter(&mut s);
    type_line(&mut s, "| pears | 120 |");
    enter(&mut s);
    type_line(&mut s, "| plums | 7 |");
    escape(&mut s.h);
    let table = saved_table(&mut s);
    assert_eq!(table.len(), 5, "header, delimiter and three rows: {table:#?}");
    for (row, want) in [(2, ["apples", "30"]), (3, ["pears", "120"]), (4, ["plums", "7"])] {
        assert_eq!(cells(&table[row]), want, "row {row}: {:?}", table[row]);
    }
    assert!(
        cells(&table[1])[1].ends_with(':'),
        "right alignment kept: {:?}",
        table[1]
    );
    let widths: Vec<usize> = table.iter().map(|l| l.chars().count()).collect();
    assert!(widths.iter().all(|w| *w == widths[0]), "aligned after Esc: {widths:?}");
    assert_eq!(drawn_rows(&s), 4, "header and three rows are drawn");
}

#[test]
fn a_pipe_first_in_the_line_under_the_table_makes_it_a_row() {
    let mut s = notes();
    type_line(&mut s, "| fruit | crates |");
    enter(&mut s);
    type_line(&mut s, "|---|---:|");
    enter(&mut s);
    type_line(&mut s, "| apples | 30 |");
    enter(&mut s);
    assert_eq!(drawn_rows(&s), 2, "the new line is not a row yet");
    type_line(&mut s, "|");
    assert_eq!(drawn_rows(&s), 3, "the pipe makes it a row");
    key(&mut s.h, KeyCode::Backspace, KeyMod::default());
    assert_eq!(drawn_rows(&s), 2, "deleting the pipe makes it a line again");
    type_line(&mut s, "just text");
    escape(&mut s.h);
    assert_eq!(saved_table(&mut s).len(), 3);
    let saved = s.saved();
    assert!(
        saved.contains("| apples |     30 |\njust text"),
        "aligned, with the plain line under it:\n{saved}"
    );
}

#[test]
fn a_header_with_the_wrong_number_of_delimiter_cells_stays_text() {
    let mut s = notes();
    type_line(&mut s, "| fruit | crates |");
    enter(&mut s);
    type_line(&mut s, "|---|---|---|");
    enter(&mut s);
    type_line(&mut s, "| apples | 30 |");
    assert!(
        framed_table(&s.h).is_empty(),
        "three delimiter cells under two header cells"
    );
    escape(&mut s.h);
    assert_eq!(s.saved().matches("| apples | 30 |").count(), 1);
}

#[test]
fn a_table_typed_into_the_middle_of_a_long_document_keeps_the_text_around_it() {
    let mut doc = String::new();
    for i in 0..150 {
        doc.push_str(&format!(
            "Paragraph {i} about the capacity of region {} and its plans.\n\n",
            i % 9
        ));
    }
    let mut s = open_session("long.md", &doc, 100, 30);
    goto_line(&mut s.h, 100);
    keys(&mut s.h, "o");
    type_line(&mut s, "| region | nodes |");
    enter(&mut s);
    type_line(&mut s, "|---|--:|");
    enter(&mut s);
    type_line(&mut s, "| eu | 14 |");
    enter(&mut s);
    type_line(&mut s, "| us | 22 |");
    escape(&mut s.h);
    let saved = s.saved();
    let lines: Vec<&str> = saved.lines().collect();
    assert_eq!(lines.len(), 300 + 4, "four new lines, nothing else changed");
    assert_eq!(lines[98], "Paragraph 49 about the capacity of region 4 and its plans.");
    assert_eq!(lines[99], "", "the blank line before the table is intact");
    assert_eq!(lines[104], "Paragraph 50 about the capacity of region 5 and its plans.");
    assert_eq!(saved_table(&mut s).len(), 4);
}

#[test]
fn enter_between_rows_moves_down_and_enter_after_the_last_opens_a_line() {
    let mut s = notes();
    type_line(&mut s, "| fruit | crates |");
    enter(&mut s);
    type_line(&mut s, "|---|---:|");
    enter(&mut s);
    type_line(&mut s, "| apples | 30 |");
    enter(&mut s);
    type_line(&mut s, "| pears | 120 |");
    escape(&mut s.h);
    goto_line(&mut s.h, 10);
    keys(&mut s.h, "A");
    enter(&mut s);
    type_line(&mut s, "!");
    escape(&mut s.h);
    let table = saved_table(&mut s);
    assert_eq!(table.len(), 4);
    assert!(
        cells(&table[3])[0].starts_with("pears"),
        "row 2 is below row 1 in the file"
    );
    assert!(
        cells(&table[2])[0].contains('!') || cells(&table[3])[0].contains('!'),
        "typed inside the table: {table:#?}"
    );
}
