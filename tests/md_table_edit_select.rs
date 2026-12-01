// Marker for mcp-lint: #[cfg(test)]
//! Selecting in a rendered Markdown table: `v` stays in one cell, `V` takes
//! whole rows, Ctrl-V takes whole columns; `d`, `y`, `p` and `P` act on them.

mod fixtures;
mod helpers;

use fixtures::keys::{colon, goto_line, key, keys};
use fixtures::md_tables::{rollout, HEADER, WIDE};
use fixtures::screen::cursor_pos;
use fixtures::session::Session;
use fixtures::table_edit::{cells, saved_table, tab};
use txv_core::event::{KeyCode, KeyMod};

fn ctrl_v(s: &mut Session) {
    key(&mut s.h, KeyCode::Char('v'), KeyMod::CTRL);
}

/// The table, aligned, as the file holds it, for comparing before and after.
fn aligned(s: &mut Session) -> Vec<String> {
    colon(&mut s.h, "fmt all");
    saved_table(s)
}

fn column(table: &[String], c: usize) -> Vec<String> {
    table
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != 1)
        .map(|(_, l)| cells(l).get(c).cloned().unwrap_or_default())
        .collect()
}

#[test]
fn ctrl_v_selects_columns_and_d_deletes_them_with_their_delimiter_cells() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER + 3);
    tab(&mut s);
    ctrl_v(&mut s);
    keys(&mut s.h, "l");
    keys(&mut s.h, "d");
    let after = saved_table(&mut s);
    assert_eq!(after.len(), before.len(), "the rows stay");
    for line in &after {
        assert_eq!(cells(line).len(), 2, "two columns left in {line:?}");
    }
    assert_eq!(column(&after, 0), column(&before, 0), "step column kept");
    assert_eq!(column(&after, 1), column(&before, 3), "rollback column kept");
    assert!(
        cells(&after[1])[0].ends_with(':'),
        "step's alignment kept: {:?}",
        after[1]
    );
}

#[test]
fn p_pastes_the_deleted_columns_to_the_right_and_capital_p_to_the_left() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER + 2);
    tab(&mut s);
    ctrl_v(&mut s);
    keys(&mut s.h, "d");
    assert_eq!(cells(&saved_table(&mut s)[0]).len(), 3);
    keys(&mut s.h, "ll");
    keys(&mut s.h, "p");
    let right = saved_table(&mut s);
    assert_eq!(
        column(&right, 2),
        column(&before, 1),
        "owner is right of the cursor's column"
    );
    assert_eq!(cells(&right[0]), ["step", "what happens", "owner", "rollback"]);
    keys(&mut s.h, "P");
    let left = saved_table(&mut s);
    assert_eq!(left.len(), before.len());
    for line in &left {
        assert_eq!(cells(line).len(), 5, "pasted a second copy: {line:?}");
    }
}

#[test]
fn y_yanks_columns_without_changing_the_table_and_a_paste_copies_them() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER + 2);
    keys(&mut s.h, "0");
    ctrl_v(&mut s);
    keys(&mut s.h, "y");
    assert_eq!(saved_table(&mut s), before, "y changes nothing");
    keys(&mut s.h, "$");
    keys(&mut s.h, "p");
    let after = saved_table(&mut s);
    assert_eq!(
        column(&after, 4),
        column(&before, 0),
        "step copied to the right of the last column"
    );
    assert_eq!(column(&after, 0), column(&before, 0));
}

#[test]
fn a_column_edit_is_one_undo_step() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER + 2);
    tab(&mut s);
    ctrl_v(&mut s);
    keys(&mut s.h, "ld");
    keys(&mut s.h, "p");
    keys(&mut s.h, "u");
    assert_eq!(cells(&saved_table(&mut s)[0]).len(), 2, "undid the paste only");
    keys(&mut s.h, "u");
    assert_eq!(saved_table(&mut s), before, "undid the delete");
}

#[test]
fn deleting_every_column_removes_the_table_and_keeps_the_text_around_it() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    keys(&mut s.h, "0");
    ctrl_v(&mut s);
    keys(&mut s.h, "$d");
    let text = s.saved();
    assert!(saved_table(&mut s).is_empty(), "no table lines left");
    assert!(
        text.contains("before the next one.\n\n\nQuestions go")
            || text.contains("before the next one.\n\nQuestions go"),
        "{text}"
    );
    keys(&mut s.h, "u");
    assert_eq!(saved_table(&mut s).len(), 7, "undo brings it back");
}

#[test]
fn escape_cancels_a_column_selection_and_other_keys_extend_nothing() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER + 2);
    ctrl_v(&mut s);
    keys(&mut s.h, "ll");
    key(&mut s.h, KeyCode::Esc, KeyMod::default());
    keys(&mut s.h, "d");
    assert_eq!(saved_table(&mut s), before, "a lone d after Esc waits for a motion");
}

#[test]
fn capital_v_selects_whole_rows_and_d_y_p_work_on_them() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER + 3);
    keys(&mut s.h, "Vjd");
    let after = saved_table(&mut s);
    assert_eq!(after.len(), before.len() - 2, "two rows deleted");
    assert_eq!(cells(&after[2])[0], "1");
    assert_eq!(cells(&after[3])[0], "4");
    keys(&mut s.h, "p");
    let pasted = saved_table(&mut s);
    assert_eq!(pasted.len(), before.len(), "pasted back under the cursor's row");
    assert_eq!(cells(&pasted[3])[0], "4", "the cursor was left on row 4");
    assert_eq!(cells(&pasted[4])[0], "2", "the two rows come back right under it");
    assert_eq!(cells(&pasted[5])[0], "3");
    keys(&mut s.h, "u");
    assert_eq!(saved_table(&mut s).len(), before.len() - 2);
}

#[test]
fn a_row_selection_over_the_header_takes_the_delimiter_row_too() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER);
    keys(&mut s.h, "Vd");
    let text = s.saved();
    assert!(!text.contains("| step"), "header gone");
    assert!(!text.contains("| ---"), "delimiter row gone with it");
}

#[test]
fn v_over_every_row_deletes_copies_and_pastes_the_whole_table() {
    let mut s = rollout(WIDE);
    let before = aligned(&mut s);
    goto_line(&mut s.h, HEADER);
    keys(&mut s.h, "VGy");
    keys(&mut s.h, "G");
    keys(&mut s.h, "p");
    let text = s.saved();
    let copies = text.lines().filter(|l| l.starts_with("| step")).count();
    assert_eq!(copies, 2, "the table, pasted a second time:\n{text}");
    goto_line(&mut s.h, HEADER);
    keys(&mut s.h, "V");
    for _ in 0..before.len() {
        keys(&mut s.h, "j");
    }
    keys(&mut s.h, "d");
    assert_eq!(saved_table(&mut s).len(), before.len(), "one table deleted, one left");
}

#[test]
fn row_paste_never_lands_between_the_header_and_the_delimiter() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 4);
    keys(&mut s.h, "yy");
    goto_line(&mut s.h, HEADER);
    keys(&mut s.h, "p");
    let table = saved_table(&mut s);
    assert!(
        cells(&table[1])[0].starts_with('-') || cells(&table[1])[0].starts_with(':'),
        "{table:#?}"
    );
    assert_eq!(cells(&table[2])[0], "3", "the row is the first body row: {table:#?}");
    assert_eq!(table.len(), 8);
}

#[test]
fn v_selects_inside_one_cell_and_cannot_cross_its_border() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    tab(&mut s);
    tab(&mut s);
    keys(&mut s.h, "v");
    keys(&mut s.h, "$");
    keys(&mut s.h, "llllllllll");
    keys(&mut s.h, "d");
    let row = cells(&saved_table(&mut s)[2]);
    assert_eq!(row.len(), 4);
    assert_eq!(row[1], "sre", "the neighbours are untouched");
    assert_eq!(row[3], "Re-add the pool and page the owner");
    assert_ne!(
        row[2], "Drain the canary pool, then shift 5% of traffic",
        "the cell lost its selected text"
    );
    assert!(row[2].is_empty() || row[2].len() < 10, "{row:?}");
}

#[test]
fn v_with_words_stops_at_the_end_of_the_cell() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 3);
    tab(&mut s);
    tab(&mut s);
    keys(&mut s.h, "vwwwwwwwwwwwwwwwwwwww");
    let (line, _) = cursor_pos(&s.h);
    assert_eq!(line, HEADER + 3, "still on the row");
    keys(&mut s.h, "y");
    keys(&mut s.h, "$p");
    let row = cells(&saved_table(&mut s)[3]);
    assert!(row[3].ends_with("regresses"), "the cell text was pasted: {row:?}");
    assert!(!row[3].contains("payments"), "the yank held only this cell: {row:?}");
}
