// Marker for mcp-lint: #[cfg(test)]
use super::cell_pos::CellPos;
use super::ops_columns::{merge_columns, split_cell};
use super::ops_rows::add_row;
use super::ops_sort::sort_rows;
use super::table::MdTable;
use super::table_edit::TableEdit;

const SERVICES: [&str; 8] = [
    "| Service | Owner | Cost |",
    "|:--|--|--:|",
    "| billing-api | dana | $1,200 |",
    "| auth | Mo | $95.50 |",
    "| search | lee | 10 |",
    "| Alerts | | 9 |",
    "| mail | dana | $1,200 |",
    "| cdn | Mo | |",
];

fn table() -> MdTable {
    MdTable::parse(&SERVICES).expect("table")
}

fn body(t: &MdTable, col: usize) -> Vec<String> {
    t.rows().iter().map(|r| r[col].clone()).collect()
}

fn lines(t: &MdTable, pos: CellPos) -> Vec<String> {
    TableEdit::of(t, "", pos).lines().to_vec()
}

#[test]
fn cell_pos_maps_a_file_column_to_cell_and_offset() {
    let line = "| billing-api | dana | $1,200 |";
    assert_eq!(CellPos::at(line, 2, 0), CellPos::new(2, 0, 0));
    assert_eq!(CellPos::at(line, 2, 5), CellPos::new(2, 0, 3));
    assert_eq!(CellPos::at(line, 2, 17), CellPos::new(2, 1, 1));
}

#[test]
fn cell_pos_past_the_end_lands_in_the_last_cell() {
    let line = "| a | b |";
    assert_eq!(CellPos::at(line, 0, 40).cell(), 1);
}

#[test]
fn split_in_the_middle_moves_the_tail_to_a_new_cell() {
    let (t, pos) = split_cell(&table(), CellPos::new(2, 0, 7)).expect("split");
    assert_eq!(t.ncols(), 4);
    assert_eq!(t.cells(2).expect("row")[..2], ["billing", "-api"]);
    assert_eq!(pos, CellPos::new(2, 1, 0));
}

#[test]
fn split_adds_an_empty_cell_to_every_other_row() {
    let (t, _) = split_cell(&table(), CellPos::new(3, 1, 0)).expect("split");
    for row in t.rows() {
        assert_eq!(row.len(), 4);
    }
    assert_eq!(body(&t, 2), vec!["", "Mo", "", "", "", ""]);
    assert_eq!(body(&t, 1), vec!["dana", "", "lee", "", "dana", "Mo"]);
    assert_eq!(t.header()[2], "");
}

#[test]
fn split_at_cell_start_and_end_keeps_all_text_on_one_side() {
    let (t, _) = split_cell(&table(), CellPos::new(2, 0, 0)).expect("start");
    assert_eq!(t.cells(2).expect("row")[..2], ["", "billing-api"]);
    let (t, _) = split_cell(&table(), CellPos::new(2, 0, 11)).expect("end");
    assert_eq!(t.cells(2).expect("row")[..2], ["billing-api", ""]);
}

#[test]
fn split_never_cuts_an_escaped_pipe() {
    let src = ["| a | b |", "|--|--|", r"| x\|y | z |"];
    let t = MdTable::parse(&src).expect("table");
    let (t, _) = split_cell(&t, CellPos::new(2, 0, 2)).expect("split");
    assert_eq!(t.cells(2).expect("row")[..2], ["x", r"\|y"]);
}

#[test]
fn split_on_the_delimiter_row_is_refused() {
    assert!(split_cell(&table(), CellPos::new(1, 0, 0)).is_none());
}

#[test]
fn split_widens_the_aligns_with_a_default_column() {
    let (t, _) = split_cell(&table(), CellPos::new(2, 0, 3)).expect("split");
    assert_eq!(t.aligns().len(), 4);
    let delimiter = &lines(&t, CellPos::new(0, 0, 0))[1];
    assert_eq!(delimiter.matches('|').count(), 5);
    assert!(delimiter.starts_with("| :-") && delimiter.ends_with("-: |"));
}

#[test]
fn merge_joins_the_texts_in_every_row() {
    let (t, pos) = merge_columns(&table(), 1, 2).expect("merge");
    assert_eq!(t.ncols(), 2);
    assert_eq!(t.header()[0], "Service Owner");
    assert_eq!(body(&t, 0)[0], "billing-api dana");
    assert_eq!(body(&t, 0)[3], "Alerts 9".replace(" 9", ""));
    assert_eq!(pos, CellPos::new(2, 0, 11));
}

#[test]
fn merge_keeps_the_left_alignment_and_drops_the_right() {
    let (t, _) = merge_columns(&table(), 2, 0).expect("merge");
    assert_eq!(t.aligns().len(), 2);
    assert_eq!(lines(&t, CellPos::new(0, 0, 0))[1].matches(':').count(), 1);
    assert!(lines(&t, CellPos::new(0, 0, 0))[1].starts_with("| :-"));
}

#[test]
fn merge_of_the_first_column_is_refused() {
    assert!(merge_columns(&table(), 0, 2).is_none());
    assert!(merge_columns(&table(), 3, 2).is_none());
}

#[test]
fn merge_with_an_empty_neighbour_adds_no_stray_space() {
    let (t, _) = merge_columns(&table(), 2, 7).expect("merge");
    assert_eq!(body(&t, 1)[5], "Mo");
    assert_eq!(body(&t, 1)[3], "9");
}

#[test]
fn add_row_inserts_an_empty_row_at_the_index() {
    let (t, pos) = add_row(&table(), 1);
    assert_eq!(t.rows().len(), 7);
    assert_eq!(t.rows()[1], vec!["", "", ""]);
    assert_eq!(t.rows()[2][0], "auth");
    assert_eq!(pos, CellPos::new(3, 0, 0));
}

#[test]
fn add_row_past_the_end_appends() {
    let (t, pos) = add_row(&table(), 99);
    assert_eq!(t.rows().len(), 7);
    assert_eq!(t.rows()[6], vec!["", "", ""]);
    assert_eq!(pos.line(), 8);
}

#[test]
fn add_row_works_on_a_table_without_body_rows() {
    let t = MdTable::parse(&["| a | b |", "|--|--|"]).expect("table");
    let (t, pos) = add_row(&t, 0);
    assert_eq!(t.rows().len(), 1);
    assert_eq!(pos, CellPos::new(2, 0, 0));
}

#[test]
fn sort_orders_numbers_by_value_with_currency() {
    let t = sort_rows(&table(), 2, false).expect("sorted");
    assert_eq!(body(&t, 2), vec!["9", "10", "$95.50", "$1,200", "$1,200", ""]);
}

#[test]
fn sort_descending_is_stable_and_keeps_empties_last() {
    let t = sort_rows(&table(), 2, true).expect("sorted");
    assert_eq!(body(&t, 2), vec!["$1,200", "$1,200", "$95.50", "10", "9", ""]);
    assert_eq!(body(&t, 0)[..2], ["billing-api", "mail"]);
}

#[test]
fn sort_text_ignores_case_and_keeps_ties_in_order() {
    let t = sort_rows(&table(), 1, false).expect("sorted");
    assert_eq!(body(&t, 1), vec!["dana", "dana", "lee", "Mo", "Mo", ""]);
    assert_eq!(
        body(&t, 0),
        vec!["billing-api", "mail", "search", "auth", "cdn", "Alerts"]
    );
    let t = sort_rows(&table(), 0, false).expect("sorted");
    assert_eq!(body(&t, 0)[0], "Alerts");
    assert_eq!(body(&t, 0)[1], "auth");
}

#[test]
fn sort_leaves_the_header_and_delimiter_alone() {
    let t = sort_rows(&table(), 0, false).expect("sorted");
    let out = lines(&t, CellPos::new(0, 0, 0));
    assert!(out[0].starts_with("| Service"));
    assert!(out[1].starts_with("| :-"));
}

#[test]
fn sort_by_a_missing_column_is_refused() {
    assert!(sort_rows(&table(), 3, false).is_none());
}

#[test]
fn table_edit_puts_the_cursor_on_the_same_word_after_realigning() {
    let (t, pos) = split_cell(&table(), CellPos::new(3, 0, 2)).expect("split");
    let edit = TableEdit::of(&t, "  ", pos);
    let (line, col) = edit.cursor();
    assert_eq!(line, 3);
    assert_eq!(&edit.lines()[3][col..col + 2], "th");
    assert!(edit.lines().iter().all(|l| l.starts_with("  |")));
}
