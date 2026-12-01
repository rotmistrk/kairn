// Marker for mcp-lint: #[cfg(test)]
//! Moving the cursor in a rendered Markdown table with the arrow keys and
//! h j k l w b e: it behaves naturally across cells and rows, and the
//! status bar keeps showing the physical line and column of the file.

mod fixtures;
mod helpers;

use fixtures::keys::{goto_line, key, keys};
use fixtures::md_tables::{rollout, HEADER, WIDE};
use fixtures::screen::cursor_pos;
use fixtures::session::Session;
use fixtures::table_edit::{cells, saved_table, tabs};
use txv_core::event::{KeyCode, KeyMod};

/// 1-based file column of the first character of `needle` on the cursor's
/// line, as the status bar would show it.
fn col_of(s: &mut Session, line: usize, needle: &str) -> usize {
    let text = s.saved();
    let row = text.lines().nth(line - 1).unwrap_or_default().to_string();
    row.find(needle).map_or(0, |b| row[..b].chars().count() + 1)
}

fn press(s: &mut Session, code: KeyCode) {
    key(&mut s.h, code, KeyMod::default());
}

#[test]
fn l_and_h_step_over_cell_borders() {
    let mut s = rollout(WIDE);
    let row = HEADER + 2;
    goto_line(&mut s.h, row);
    keys(&mut s.h, "0");
    let (sre, one) = (col_of(&mut s, row, "sre"), col_of(&mut s, row, "1"));
    assert_eq!(cursor_pos(&s.h), (row, one), "0 is the first character of the row");
    keys(&mut s.h, "l");
    assert_eq!(
        cursor_pos(&s.h),
        (row, sre),
        "l from a one-character cell lands in the next cell"
    );
    keys(&mut s.h, "h");
    assert_eq!(cursor_pos(&s.h), (row, one), "h comes back to the last character");
    keys(&mut s.h, "lll");
    assert_eq!(
        cursor_pos(&s.h),
        (row, sre + 2),
        "inside a cell it is a character at a time"
    );
}

#[test]
fn the_arrow_keys_do_the_same_in_normal_and_insert_mode() {
    let mut s = rollout(WIDE);
    let row = HEADER + 3;
    goto_line(&mut s.h, row);
    keys(&mut s.h, "0");
    let (payments, two) = (col_of(&mut s, row, "payments"), col_of(&mut s, row, "2"));
    press(&mut s, KeyCode::Right);
    assert_eq!(cursor_pos(&s.h), (row, payments));
    press(&mut s, KeyCode::Left);
    assert_eq!(cursor_pos(&s.h), (row, two));
    keys(&mut s.h, "A");
    assert_eq!(cursor_pos(&s.h), (row, two + 1), "insert mode may sit after the text");
    press(&mut s, KeyCode::Right);
    assert_eq!(cursor_pos(&s.h), (row, payments), "Right leaves the cell");
    press(&mut s, KeyCode::Left);
    assert_eq!(
        cursor_pos(&s.h),
        (row, two + 1),
        "Left comes back to the end of the cell"
    );
    press(&mut s, KeyCode::Down);
    assert_eq!(cursor_pos(&s.h).0, row + 1);
    press(&mut s, KeyCode::Up);
    press(&mut s, KeyCode::Up);
    assert_eq!(cursor_pos(&s.h).0, row - 1);
}

#[test]
fn the_cursor_stops_at_the_ends_of_a_row_and_never_sits_on_a_pipe() {
    let mut s = rollout(WIDE);
    let row = HEADER + 2;
    goto_line(&mut s.h, row);
    keys(&mut s.h, "$");
    let end = cursor_pos(&s.h).1;
    keys(&mut s.h, "lll");
    assert_eq!(cursor_pos(&s.h), (row, end), "l at the end of the row stays");
    keys(&mut s.h, "0hhh");
    let start = cursor_pos(&s.h).1;
    assert_eq!(start, col_of(&mut s, row, "1"));
    let text = s.saved();
    let line = text.lines().nth(row - 1).unwrap_or_default();
    assert_ne!(
        line.chars().nth(end - 1),
        Some('|'),
        "the end is a character of the last cell"
    );
}

#[test]
fn w_walks_the_words_of_a_cell_and_then_the_next_cells_and_rows() {
    let mut s = rollout(WIDE);
    let row = HEADER + 3;
    goto_line(&mut s.h, row);
    tabs(&mut s, 2);
    let first = cursor_pos(&s.h).1;
    assert_eq!(first, col_of(&mut s, row, "Compare"));
    keys(&mut s.h, "w");
    assert_eq!(cursor_pos(&s.h), (row, col_of(&mut s, row, "p99")));
    keys(&mut s.h, "2w");
    assert_eq!(
        cursor_pos(&s.h),
        (row, col_of(&mut s, row, "and error")),
        "a count repeats it"
    );
    keys(&mut s.h, "wwwwww");
    assert_eq!(
        cursor_pos(&s.h).1,
        col_of(&mut s, row, "<br>"),
        "the break is a word of its own"
    );
    keys(&mut s.h, "wwwwwww");
    assert_eq!(
        cursor_pos(&s.h),
        (row, col_of(&mut s, row, "See")),
        "ran on into the next cell"
    );
    keys(&mut s.h, "$w");
    assert_eq!(
        cursor_pos(&s.h).0,
        row + 1,
        "w from the end of a row goes to the next row"
    );
    assert_eq!(cursor_pos(&s.h).1, col_of(&mut s, row + 1, "3"));
}

#[test]
fn b_and_e_move_back_and_to_word_ends() {
    let mut s = rollout(WIDE);
    let row = HEADER + 3;
    goto_line(&mut s.h, row);
    tabs(&mut s, 2);
    keys(&mut s.h, "e");
    assert_eq!(
        cursor_pos(&s.h),
        (row, col_of(&mut s, row, "Compare") + 6),
        "end of the first word"
    );
    keys(&mut s.h, "e");
    assert_eq!(cursor_pos(&s.h), (row, col_of(&mut s, row, "p99") + 2));
    keys(&mut s.h, "b");
    assert_eq!(
        cursor_pos(&s.h),
        (row, col_of(&mut s, row, "p99")),
        "b: start of this word"
    );
    keys(&mut s.h, "bb");
    assert_eq!(
        cursor_pos(&s.h),
        (row, col_of(&mut s, row, "payments")),
        "b crosses into the cell before"
    );
    keys(&mut s.h, "b");
    assert_eq!(cursor_pos(&s.h), (row, col_of(&mut s, row, "2")));
    keys(&mut s.h, "b");
    assert_eq!(cursor_pos(&s.h).0, row - 1, "and on to the previous row");
}

#[test]
fn words_stay_inside_the_cell_for_operators() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    tabs(&mut s, 2);
    keys(&mut s.h, "dw");
    let row = cells(&saved_table(&mut s)[2]);
    assert!(row[2].starts_with("the canary"), "dw took one word: {row:?}");
    assert_eq!(row.len(), 4);
}
