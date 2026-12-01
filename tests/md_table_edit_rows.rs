// Marker for mcp-lint: #[cfg(test)]
//! Moving by screen row with j and k in a rendered Markdown table, and
//! opening rows and lines with o and O.

mod fixtures;
mod helpers;

use fixtures::keys::{escape, goto_line, key, keys};
use fixtures::md_tables::{rollout, HEADER, NARROW, WIDE};
use fixtures::screen::{cursor_pos, framed_table};
use fixtures::session::{open_session, Session};
use fixtures::table_edit::{cells, saved_table, tab, tabs};
use txv_core::event::{KeyCode, KeyMod};

#[test]
fn j_and_k_keep_their_column_over_short_and_long_rows() {
    let doc = "# Notes\n\n| id | note |\n|---|---|\n| 1 | a long note about the rollout plan |\n| 2 | x |\n\
               | 3 | a long note about the rollout plan |\n| 4 | another long note about the plan |\n";
    let mut s = open_session("notes.md", doc, 100, 30);
    goto_line(&mut s.h, 5);
    tab(&mut s);
    keys(&mut s.h, "w");
    keys(&mut s.h, "w");
    keys(&mut s.h, "w");
    let (_, far) = cursor_pos(&s.h);
    assert!(far > 20, "a word far into the cell: {far}");
    keys(&mut s.h, "j");
    let (line, short) = cursor_pos(&s.h);
    assert_eq!(line, 6);
    assert!(short < far, "clipped to the short cell: {short}");
    keys(&mut s.h, "j");
    assert_eq!(
        cursor_pos(&s.h),
        (7, far),
        "back at the column the run of moves aimed for"
    );
    keys(&mut s.h, "kk");
    assert_eq!(cursor_pos(&s.h), (5, far));
    keys(&mut s.h, "l");
    keys(&mut s.h, "j");
    keys(&mut s.h, "j");
    assert_ne!(cursor_pos(&s.h).1, far, "a horizontal move starts a new aim");
}

#[test]
fn j_and_k_step_through_the_screen_rows_of_a_wrapped_cell() {
    let mut s = rollout(NARROW);
    goto_line(&mut s.h, HEADER + 3);
    tabs(&mut s, 2);
    let start = cursor_pos(&s.h).1;
    keys(&mut s.h, "j");
    let (line, col) = cursor_pos(&s.h);
    assert_eq!(line, HEADER + 3, "the second screen row of the same file line");
    assert!(col > start, "further into the text: {col} after {start}");
    keys(&mut s.h, "k");
    assert_eq!(cursor_pos(&s.h), (HEADER + 3, start), "and back");
}

#[test]
fn o_under_the_last_row_opens_a_plain_line_that_becomes_a_row_with_a_pipe() {
    let mut s = rollout(WIDE);
    let rows = saved_table(&mut s).len();
    goto_line(&mut s.h, HEADER + 6);
    keys(&mut s.h, "o");
    keys(&mut s.h, "just a note");
    escape(&mut s.h);
    let text = s.saved();
    assert!(
        text.contains("identity |") && text.contains("\njust a note\n"),
        "a line, not a row"
    );
    assert_eq!(saved_table(&mut s).len(), rows, "the table did not grow");
    goto_line(&mut s.h, HEADER + 6);
    keys(&mut s.h, "o|");
    let drawn = |s: &Session| framed_table(&s.h).iter().filter(|r| r.starts_with('│')).count();
    let with_row = drawn(&s);
    key(&mut s.h, KeyCode::Backspace, KeyMod::default());
    assert_eq!(
        drawn(&s) + 1,
        with_row,
        "Backspace on that pipe takes the row away again"
    );
    keys(&mut s.h, "|");
    assert_eq!(drawn(&s), with_row, "a pipe first in a line makes it a row");
    escape(&mut s.h);
    assert_eq!(
        saved_table(&mut s).len(),
        rows + 1,
        "and it is a row of the table in the file"
    );
    assert_eq!(
        cells(&saved_table(&mut s)[rows]).len(),
        4,
        "padded to the table's columns"
    );
    keys(&mut s.h, "dd");
    assert_eq!(saved_table(&mut s).len(), rows, "dd removes a row like any line");
}

#[test]
fn capital_o_above_the_header_opens_a_plain_line_and_inside_the_table_a_row() {
    let mut s = rollout(WIDE);
    let rows = saved_table(&mut s).len();
    goto_line(&mut s.h, HEADER);
    keys(&mut s.h, "Oabove");
    escape(&mut s.h);
    assert_eq!(saved_table(&mut s).len(), rows);
    assert!(s.saved().contains("\nabove\n| step"));
    goto_line(&mut s.h, HEADER + 4);
    keys(&mut s.h, "Onew");
    escape(&mut s.h);
    assert_eq!(saved_table(&mut s).len(), rows + 1);
}
