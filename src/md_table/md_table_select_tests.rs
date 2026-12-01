// Marker for mcp-lint: #[cfg(test)]
use std::iter::once;

use super::ops_select::{delete_columns, insert_columns, take_columns};
use super::table::MdTable;

const SERVICES: [&str; 6] = [
    "| Service | Owner | Cost | Region |",
    "|:--|--|--:|:-:|",
    "| billing-api | dana | $1,200 | eu |",
    "| auth | Mo | $95.50 | us |",
    "| search | lee | 10 | ap |",
    "| mail | | 9 | eu |",
];

fn table() -> MdTable {
    MdTable::parse(&SERVICES).expect("table")
}

fn column(t: &MdTable, c: usize) -> Vec<String> {
    once(t.header()[c].clone())
        .chain(t.rows().iter().map(|r| r[c].clone()))
        .collect()
}

#[test]
fn take_gives_the_columns_with_header_and_alignment() {
    let clip = take_columns(&table(), 1, 2);
    assert_eq!(clip.width(), 2);
    assert_eq!(clip.rows()[0], ["Owner", "Cost"]);
    assert_eq!(clip.rows()[1], ["dana", "$1,200"]);
    assert_eq!(clip.rows()[4], ["", "9"]);
    assert_eq!(clip.text().lines().next(), Some("| Owner | Cost |"));
}

#[test]
fn delete_removes_the_columns_in_every_row_and_the_delimiter() {
    let t = delete_columns(&table(), 1, 2).expect("columns left");
    assert_eq!(t.ncols(), 2);
    assert_eq!(column(&t, 0), ["Service", "billing-api", "auth", "search", "mail"]);
    assert_eq!(column(&t, 1), ["Region", "eu", "us", "ap", "eu"]);
    assert_eq!(t.align(0), table().align(0));
    assert_eq!(t.align(1), table().align(3), "the Region column keeps its alignment");
}

#[test]
fn deleting_every_column_leaves_no_table() {
    assert!(delete_columns(&table(), 0, 3).is_none());
    assert!(delete_columns(&table(), 0, 99).is_none());
    assert!(delete_columns(&table(), 0, 2).is_some());
}

#[test]
fn insert_puts_the_columns_before_the_given_one() {
    let clip = take_columns(&table(), 2, 2);
    let t = insert_columns(&table(), 1, &clip);
    assert_eq!(t.ncols(), 5);
    assert_eq!(column(&t, 1), ["Cost", "$1,200", "$95.50", "10", "9"]);
    assert_eq!(column(&t, 2), ["Owner", "dana", "Mo", "lee", ""]);
    assert_eq!(t.align(1), table().align(2), "alignment travels with the column");
}

#[test]
fn insert_at_the_end_appends() {
    let clip = take_columns(&table(), 0, 1);
    let t = insert_columns(&table(), 4, &clip);
    assert_eq!(t.ncols(), 6);
    assert_eq!(column(&t, 4), column(&table(), 0));
    assert_eq!(column(&t, 5), column(&table(), 1));
}

#[test]
fn a_clip_with_fewer_rows_leaves_empty_cells_and_more_rows_are_dropped() {
    let small = MdTable::parse(&["| id |", "|--|", "| 1 |", "| 2 |"]).expect("table");
    let clip = take_columns(&small, 0, 0);
    let t = insert_columns(&table(), 0, &clip);
    assert_eq!(column(&t, 0), ["id", "1", "2", "", ""]);
    let big = take_columns(&table(), 0, 0);
    let t = insert_columns(&small, 1, &big);
    assert_eq!(t.rows().len(), 2, "rows the table does not have are not added");
    assert_eq!(column(&t, 1), ["Service", "billing-api", "auth"]);
}

#[test]
fn cut_and_paste_in_the_same_table_moves_a_column() {
    let clip = take_columns(&table(), 3, 3);
    let cut = delete_columns(&table(), 3, 3).expect("left");
    let moved = insert_columns(&cut, 0, &clip);
    assert_eq!(column(&moved, 0), column(&table(), 3));
    assert_eq!(column(&moved, 1), column(&table(), 0));
    assert_eq!(moved.align(0), table().align(3));
}
