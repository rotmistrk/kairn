// Marker for mcp-lint: #[cfg(test)]
//! Moving around a rendered Markdown table with Tab, Enter and the vi keys,
//! and what each move leaves in the file.

mod fixtures;
mod helpers;

use fixtures::keys::{escape, goto_line, keys};
use fixtures::md_tables::{rollout, HEADER, NARROW, WIDE};
use fixtures::screen::cursor_line;
use fixtures::table_edit::{
    alt_enter, back_tab, cells, enter, saved_table, tab, tabs, type_at_cell_end, type_at_cell_start,
};

#[test]
fn tab_walks_the_cells_of_a_row_and_skips_the_delimiter_row() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER);
    tabs(&mut s, 3);
    type_at_cell_end(&mut s, "?");
    tab(&mut s);
    type_at_cell_start(&mut s, "#");
    let table = saved_table(&mut s);
    assert_eq!(cells(&table[0])[3], "rollback?", "header: {:?}", table[0]);
    assert_eq!(cells(&table[2])[0], "#1", "first body row: {:?}", table[2]);
    assert!(
        cells(&table[1])[0].ends_with(':'),
        "delimiter keeps its marker: {:?}",
        table[1]
    );
}

#[test]
fn shift_tab_goes_back_over_the_delimiter_row() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    back_tab(&mut s);
    type_at_cell_end(&mut s, "!");
    let table = saved_table(&mut s);
    assert_eq!(cells(&table[0])[3], "rollback!", "header: {:?}", table[0]);
    assert_eq!(cells(&table[2])[0], "1", "body row unchanged");
}

#[test]
fn tab_aligns_the_table_and_keeps_the_cursor_on_the_same_word() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 3);
    keys(&mut s.h, "A");
    keys(
        &mut s.h,
        " and a very long addition to this cell that widens the column",
    );
    tab(&mut s);
    keys(&mut s.h, "now");
    escape(&mut s.h);
    let table = saved_table(&mut s);
    // The CJK row is as wide on screen with fewer characters; skip it.
    let widths: Vec<usize> = table
        .iter()
        .filter(|l| !l.contains("山田"))
        .map(|l| l.chars().count())
        .collect();
    assert!(widths.iter().all(|w| *w == widths[0]), "aligned after Tab: {widths:?}");
    let row = cells(&table[3]);
    assert!(row[0].ends_with("widens the column"), "{row:?}");
    assert!(
        row[1].starts_with("now"),
        "typed at the start of the next cell: {row:?}"
    );
}

#[test]
fn enter_goes_to_the_same_column_of_the_next_row() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    tabs(&mut s, 2);
    keys(&mut s.h, "I");
    enter(&mut s);
    keys(&mut s.h, "X");
    escape(&mut s.h);
    let table = saved_table(&mut s);
    assert!(
        cells(&table[2])[2].starts_with("Drain"),
        "row 1 untouched: {:?}",
        table[2]
    );
    assert!(
        cells(&table[3])[2].starts_with("XCompare"),
        "typed in row 2: {:?}",
        table[3]
    );
    assert_eq!(table.len(), 7, "no row was added");
}

#[test]
fn enter_in_the_last_row_opens_a_line_that_a_pipe_turns_into_a_row() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 6);
    tabs(&mut s, 1);
    keys(&mut s.h, "I");
    enter(&mut s);
    keys(&mut s.h, "| 6 | sre | check the dashboards");
    escape(&mut s.h);
    let text = s.saved();
    let table = saved_table(&mut s);
    assert_eq!(table.len(), 8, "one row added: {table:#?}");
    assert_eq!(cells(&table[7]), vec!["6", "sre", "check the dashboards", ""]);
    assert!(
        text.contains("\n\nQuestions go to the on-call channel."),
        "text after the table kept"
    );
}

#[test]
fn tab_in_the_last_cell_in_insert_mode_adds_a_row() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 6);
    keys(&mut s.h, "$");
    keys(&mut s.h, "a");
    tab(&mut s);
    keys(&mut s.h, "6");
    escape(&mut s.h);
    let table = saved_table(&mut s);
    assert_eq!(table.len(), 8, "{table:#?}");
    assert_eq!(cells(&table[7])[0], "6");
}

#[test]
fn tab_in_the_last_cell_in_normal_mode_adds_nothing() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 6);
    keys(&mut s.h, "$");
    tab(&mut s);
    assert_eq!(saved_table(&mut s).len(), 7);
}

#[test]
fn alt_enter_inserts_a_line_break_in_the_cell() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    tabs(&mut s, 2);
    keys(&mut s.h, "A");
    alt_enter(&mut s);
    keys(&mut s.h, "then verify");
    escape(&mut s.h);
    let table = saved_table(&mut s);
    assert!(
        cells(&table[2])[2].ends_with("traffic<br>then verify"),
        "{:?}",
        table[2]
    );
    assert_eq!(table.len(), 7);
}

#[test]
fn j_and_k_skip_the_delimiter_row_and_take_counts() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER);
    keys(&mut s.h, "j");
    assert_eq!(cursor_line(&s.h), HEADER + 2, "j from the header skips the delimiter");
    keys(&mut s.h, "k");
    assert_eq!(cursor_line(&s.h), HEADER);
    keys(&mut s.h, "3j");
    assert_eq!(cursor_line(&s.h), HEADER + 4, "3j: three rows down");
}

#[test]
fn j_moves_through_the_screen_rows_of_a_wrapped_cell_first() {
    let mut s = rollout(NARROW);
    goto_line(&mut s.h, HEADER + 3);
    tabs(&mut s, 2);
    keys(&mut s.h, "j");
    assert_eq!(cursor_line(&s.h), HEADER + 3, "still in the wrapped row");
    let mut presses = 1;
    while cursor_line(&s.h) == HEADER + 3 && presses < 20 {
        keys(&mut s.h, "j");
        presses += 1;
    }
    assert_eq!(cursor_line(&s.h), HEADER + 4, "left the row after its last screen line");
    assert!(presses > 2, "the cell is several screen lines tall: {presses}");
}

#[test]
fn h_and_l_step_over_the_cell_border() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    keys(&mut s.h, "ll");
    type_at_cell_start(&mut s, "A");
    let table = saved_table(&mut s);
    assert_eq!(
        cells(&table[2])[0],
        "1",
        "l from a one-character cell went on to the next cell"
    );
    assert_eq!(cells(&table[2])[1], "Asre", "{:?}", table[2]);
    keys(&mut s.h, "h");
    type_at_cell_end(&mut s, "Z");
    assert_eq!(cells(&saved_table(&mut s)[2])[0], "1Z");
}

#[test]
fn zero_and_dollar_go_to_the_ends_of_the_row() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    keys(&mut s.h, "$");
    type_at_cell_end(&mut s, "!");
    keys(&mut s.h, "0");
    type_at_cell_start(&mut s, "<");
    let row = cells(&saved_table(&mut s)[2]);
    assert!(row[3].ends_with("owner!"), "{row:?}");
    assert_eq!(row[0], "<1");
}

#[test]
fn an_operator_keeps_its_motion_inside_a_table() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    tabs(&mut s, 2);
    keys(&mut s.h, "dw");
    let row = cells(&saved_table(&mut s)[2]);
    assert!(row[2].starts_with("the canary"), "dw removed one word: {row:?}");
}
