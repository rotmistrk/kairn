// Marker for mcp-lint: #[cfg(test)]
//! Adding, splitting and merging columns of a rendered Markdown table, rows
//! with o and O, the cell-limited D and C, and undo.

mod fixtures;
mod helpers;

use fixtures::keys::{escape, goto_line, keys};
use fixtures::md_tables::{rollout, HEADER, WIDE};
use fixtures::plans::rollout_doc;
use fixtures::session::open_session;
use fixtures::session::Session;
use fixtures::table_edit::{backspace, cells, ctrl_v, delete, enter, saved_table, tab, tabs};
use txv_core::event::{KeyCode, KeyMod};

/// The document with its table aligned, as the file is after any table edit.
fn aligned(s: &mut Session) -> String {
    fixtures::keys::colon(&mut s.h, "fmt all");
    s.saved()
}

#[test]
fn a_pipe_splits_the_cell_and_every_row_gets_a_column() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 5);
    tab(&mut s);
    keys(&mut s.h, "Igro|");
    escape(&mut s.h);
    let table = saved_table(&mut s);
    for line in &table {
        assert_eq!(cells(line).len(), 5, "five columns in {line:?}");
    }
    let row = cells(&table[5]);
    assert_eq!(&row[1..3], ["gro", "growth"], "{row:?}");
    assert_eq!(cells(&table[0])[2], "", "empty header cell");
    assert!(cells(&table[1])[2].starts_with("---"), "delimiter cell: {:?}", table[1]);
}

#[test]
fn a_pipe_after_ctrl_v_or_a_backslash_stays_text() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    tab(&mut s);
    keys(&mut s.h, "A");
    ctrl_v(&mut s);
    keys(&mut s.h, "|x\\|y");
    escape(&mut s.h);
    let table = saved_table(&mut s);
    assert_eq!(cells(&table[2]).len(), 4, "still four columns: {:?}", table[2]);
    assert_eq!(cells(&table[2])[1], "sre\\|x\\|y");
}

#[test]
fn backspace_at_a_cell_start_marks_then_merges_the_columns() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER);
    tab(&mut s);
    keys(&mut s.h, "I");
    backspace(&mut s);
    assert!(s.h.contains("again merges"), "status explains the mark");
    assert_eq!(s.on_disk(), before, "the first Backspace changes nothing");
    backspace(&mut s);
    escape(&mut s.h);
    let table = saved_table(&mut s);
    for line in &table {
        assert_eq!(cells(line).len(), 3, "three columns in {line:?}");
    }
    assert_eq!(cells(&table[0])[0], "step owner");
    assert_eq!(cells(&table[2])[0], "1 sre");
    assert!(
        cells(&table[1])[0].ends_with(':'),
        "left column's alignment kept: {:?}",
        table[1]
    );
}

#[test]
fn any_other_key_cancels_the_merge_mark() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER);
    tab(&mut s);
    keys(&mut s.h, "I");
    backspace(&mut s);
    s.h.inject_key(KeyCode::Right, KeyMod::default());
    s.h.run_cycles(2);
    s.h.inject_key(KeyCode::Left, KeyMod::default());
    s.h.run_cycles(2);
    backspace(&mut s);
    escape(&mut s.h);
    for line in saved_table(&mut s) {
        assert_eq!(cells(&line).len(), 4, "no merge happened: {line:?}");
    }
}

#[test]
fn delete_at_a_cell_end_merges_with_the_column_on_the_right() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER);
    keys(&mut s.h, "A");
    delete(&mut s);
    delete(&mut s);
    escape(&mut s.h);
    let table = saved_table(&mut s);
    assert_eq!(cells(&table[0])[0], "step owner");
    assert_eq!(cells(&table[0]).len(), 3);
}

#[test]
fn backspace_in_the_first_column_changes_nothing() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER + 2);
    keys(&mut s.h, "I");
    backspace(&mut s);
    backspace(&mut s);
    escape(&mut s.h);
    assert_eq!(s.saved(), before, "no column to merge with");
}

#[test]
fn a_merge_is_one_undo_step() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER);
    tabs(&mut s, 2);
    keys(&mut s.h, "I");
    backspace(&mut s);
    backspace(&mut s);
    escape(&mut s.h);
    keys(&mut s.h, "u");
    assert_eq!(s.saved(), before);
}

#[test]
fn o_and_capital_o_open_rows_and_enter_insert_mode() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 3);
    keys(&mut s.h, "ox");
    escape(&mut s.h);
    goto_line(&mut s.h, HEADER + 2);
    keys(&mut s.h, "Oy");
    escape(&mut s.h);
    let table = saved_table(&mut s);
    assert_eq!(table.len(), 9, "two rows added");
    assert_eq!(cells(&table[2])[0], "y", "O above row 2 is the new row 2");
    assert_eq!(cells(&table[3])[0], "1");
    assert_eq!(cells(&table[5])[0], "x", "o under row 3");
}

#[test]
fn o_on_the_header_adds_the_first_body_row() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER);
    keys(&mut s.h, "oz");
    escape(&mut s.h);
    let table = saved_table(&mut s);
    assert_eq!(cells(&table[2])[0], "z");
    assert_eq!(cells(&table[3])[0], "1");
}

#[test]
fn a_row_added_in_an_insert_session_is_undone_with_the_session() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER + 6);
    keys(&mut s.h, "$a");
    tab(&mut s);
    keys(&mut s.h, "six");
    enter(&mut s);
    keys(&mut s.h, "| seven");
    escape(&mut s.h);
    assert_eq!(saved_table(&mut s).len(), 9);
    keys(&mut s.h, "u");
    assert_eq!(s.saved(), before, "one u undoes the whole session");
}

#[test]
fn capital_d_and_c_stop_at_the_end_of_the_cell() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 3);
    tab(&mut s);
    keys(&mut s.h, "lD");
    let row = cells(&saved_table(&mut s)[3]);
    assert_eq!(row[1], "p", "D cut the rest of the cell: {row:?}");
    assert_eq!(row.len(), 4, "the other cells stay");
    keys(&mut s.h, "Cnew");
    escape(&mut s.h);
    assert_eq!(cells(&saved_table(&mut s)[3])[1], "pnew");
}

#[test]
fn a_crlf_file_keeps_its_line_endings_when_a_row_is_added() {
    let doc = rollout_doc().replace('\n', "\r\n");
    let mut s = open_session("crlf.md", &doc, 200, 50);
    goto_line(&mut s.h, HEADER + 6);
    tab(&mut s);
    keys(&mut s.h, "A");
    enter(&mut s);
    keys(&mut s.h, "| 6 |");
    escape(&mut s.h);
    let saved = s.saved();
    assert_eq!(
        saved.matches('\n').count(),
        saved.matches("\r\n").count(),
        "no bare newline"
    );
    assert_eq!(saved_table(&mut s).len(), 8);
}

#[test]
fn outside_tables_and_in_raw_mode_the_keys_are_the_editor_s() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, 3);
    keys(&mut s.h, "onew paragraph");
    escape(&mut s.h);
    assert!(s.saved().contains("\nnew paragraph\n"), "o opens a line outside tables");
    let mut raw = rollout(WIDE);
    fixtures::keys::colon(&mut raw.h, "md-tables raw");
    goto_line(&mut raw.h, HEADER + 2);
    keys(&mut raw.h, "A");
    tab(&mut raw);
    escape(&mut raw.h);
    let table = saved_table(&mut raw);
    assert_eq!(table[1], "|--:|---|---|---|", "raw mode never realigns");
}
