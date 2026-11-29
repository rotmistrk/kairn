// Marker for mcp-lint: #[cfg(test)]
//! `:md-sort`: stable sort of a table's rows by a column.

mod fixtures;
mod helpers;

use fixtures::keys::{colon, goto_line, keys};
use fixtures::plans::tickets_doc;
use fixtures::session::{open_session, Session};
use fixtures::table_edit::{cells, saved_table, tab};

const ROWS: usize = 40;
/// Line of the tickets table's header in `tickets_doc`.
const HEADER: usize = 5;

fn tickets() -> Session {
    let mut s = open_session("tickets.md", &tickets_doc(ROWS), 200, 50);
    colon(&mut s.h, "fmt all");
    goto_line(&mut s.h, HEADER + 2);
    s
}

fn column(table: &[String], col: usize) -> Vec<String> {
    table[2..].iter().map(|l| cells(l)[col].clone()).collect()
}

#[test]
fn a_number_column_sorts_by_value_not_by_text() {
    let mut s = tickets();
    colon(&mut s.h, "md-sort 1 desc");
    let ids = column(&saved_table(&mut s), 0);
    let want: Vec<String> = (0..ROWS).rev().map(|i| i.to_string()).collect();
    assert_eq!(ids, want);
}

#[test]
fn rows_with_equal_keys_keep_their_order() {
    let mut s = tickets();
    tab(&mut s);
    colon(&mut s.h, "md-sort");
    let table = saved_table(&mut s);
    let owners = column(&table, 1);
    let mut sorted = owners.clone();
    sorted.sort();
    assert_eq!(owners, sorted, "grouped by owner");
    let ids: Vec<usize> = column(&table, 0)
        .iter()
        .map(|i| i.parse().unwrap_or(usize::MAX))
        .collect();
    for pair in ids.windows(2).zip(owners.windows(2)) {
        if pair.1[0] == pair.1[1] {
            assert!(pair.0[0] < pair.0[1], "same owner keeps file order: {pair:?}");
        }
    }
}

#[test]
fn the_header_the_delimiter_and_the_text_around_the_table_stay() {
    let mut s = tickets();
    let before = s.saved();
    colon(&mut s.h, "md-sort 3 desc");
    let after = s.saved();
    assert_eq!(after.lines().count(), before.lines().count());
    let (b, a): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
    assert_eq!(
        a[..HEADER + 1],
        b[..HEADER + 1],
        "text above and the table's two heading lines"
    );
    assert!(a.ends_with(&["", "End of the list."]));
    let mut rows_before = b[HEADER + 1..HEADER + 1 + ROWS].to_vec();
    let mut rows_after = a[HEADER + 1..HEADER + 1 + ROWS].to_vec();
    rows_before.sort();
    rows_after.sort();
    assert_eq!(rows_before, rows_after, "the same rows, reordered");
}

#[test]
fn a_sort_is_one_undo_step() {
    let mut s = tickets();
    let before = s.saved();
    colon(&mut s.h, "md-sort 1 desc");
    assert_ne!(s.saved(), before);
    keys(&mut s.h, "u");
    assert_eq!(s.saved(), before);
}

#[test]
fn money_and_decimals_sort_by_value_and_empty_cells_go_last() {
    let mut doc = String::from("# Budget\n\n| item | cost |\n|---|---:|\n");
    for (item, cost) in [
        ("rack", "$1,200"),
        ("cable", "$9.50"),
        ("spare", ""),
        ("switch", "$310"),
        ("fan", "$95.25"),
    ] {
        doc.push_str(&format!("| {item} | {cost} |\n"));
    }
    let mut s = open_session("budget.md", &doc, 120, 30);
    goto_line(&mut s.h, 5);
    colon(&mut s.h, "md-sort 2");
    let items = column(&saved_table(&mut s), 0);
    assert_eq!(items, ["cable", "fan", "switch", "rack", "spare"]);
}

#[test]
fn a_missing_column_or_a_cursor_outside_tables_changes_nothing() {
    let mut s = tickets();
    let before = s.saved();
    colon(&mut s.h, "md-sort 9");
    assert!(s.h.contains("has 3 columns"), "tells the user");
    assert_eq!(s.saved(), before);
    goto_line(&mut s.h, 1);
    colon(&mut s.h, "md-sort");
    assert!(s.h.contains("not in a table"), "tells the user");
    assert_eq!(s.saved(), before);
}
