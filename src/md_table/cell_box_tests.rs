// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::md_table::table::MdTable;

const NOTES: &str = "rolling restart of the canary pool, then verify the error budget";

/// The layout of column `col` of a one-row table with these cells.
fn column(delimiter: &str, header: &str, cells: &[&str], col: usize) -> ColumnLayout {
    let rows: Vec<String> = cells.iter().map(|c| format!("| {c} |")).collect();
    let mut lines = vec![format!("| {header} |"), format!("|{delimiter}|")];
    lines.extend(rows);
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let table = MdTable::parse(&refs).unwrap_or_else(|| panic!("table: {lines:?}"));
    ColumnLayout::for_table(&table)[col]
}

fn text_cell(raw: &str, width: usize, delimiter: &str) -> CellBox {
    let col = column(delimiter, "notes", &[raw], 0);
    CellBox::new(2..2 + raw.chars().count(), raw, width, &col, false)
}

fn row_text(cell: &CellBox, r: usize) -> String {
    cell.row(r).chars().iter().collect()
}

#[test]
fn a_long_cell_wraps_into_padded_rows() {
    let cell = text_cell(NOTES, 20, "---");
    assert_eq!(cell.height(), 4);
    assert_eq!(row_text(&cell, 0), "rolling restart of  ");
    assert_eq!(row_text(&cell, 1), "the canary pool,    ");
    assert_eq!(row_text(&cell, 3), "error budget        ");
    assert_eq!(row_text(&cell, 9), " ".repeat(20), "past the height: blank");
    assert!((0..4).all(|r| cell.row(r).chars().len() == 20));
}

#[test]
fn alignment_markers_pad_each_row() {
    let right = text_cell("canary pool restart", 12, "--:");
    assert_eq!(
        row_text(&right, 0),
        "canary pool ".replace("canary pool ", " canary pool")
    );
    assert_eq!(row_text(&right, 1), "     restart");
    let center = text_cell("canary pool restart", 12, ":-:");
    assert_eq!(row_text(&center, 1), "  restart   ");
}

#[test]
fn a_cut_word_ends_its_row_with_the_mark() {
    let cell = text_cell("see https://example.com/runbooks/rollback", 14, "---");
    let second = cell.row(1);
    assert_eq!(second.mark_at(), Some(13));
    assert_eq!(second.chars()[13], CUT_MARK);
    assert_eq!(cell.row(0).mark_at(), None);
}

#[test]
fn numbers_keep_their_alignment_and_never_wrap() {
    let col = column("---", "cost", &["$1,200", "$380", "$4.50"], 0);
    let cell = CellBox::new(2..6, "$380", col.width(), &col, false);
    assert_eq!(cell.height(), 1);
    assert_eq!(row_text(&cell, 0), "  $380   ");
    let (row, x) = cell.locate(2);
    assert_eq!((row, x), (0, 2), "the `$`, after the padding that lines up the points");
    assert_eq!(cell.col_at(0, 4), 4);
    assert_eq!(
        row_text(&cell, 1),
        " ".repeat(col.width()),
        "rows below a number are blank"
    );
}

#[test]
fn file_columns_map_to_screen_positions_and_back() {
    let cell = text_cell(NOTES, 20, "---");
    // Column 2 is the first letter; each row starts after the skipped space.
    assert_eq!(cell.locate(2), (0, 0));
    assert_eq!(cell.locate(2 + 19), (1, 0), "'the' starts row 1");
    assert_eq!(cell.locate(2 + 23), (1, 4));
    assert_eq!(cell.locate(2 + NOTES.len()), (3, 12), "just after the last letter");
    for col in 2..=2 + NOTES.len() {
        let (row, x) = cell.locate(col);
        let back = cell.col_at(row, x);
        let skipped_space = NOTES.chars().nth(col - 2).is_some_and(|c| c == ' ') && x == cell.locate(back).1;
        assert!(back == col || skipped_space, "col {col} -> ({row},{x}) -> {back}");
    }
}

#[test]
fn positions_inside_escapes_and_breaks_land_on_the_character_they_stand_for() {
    let raw = r"a \| b<br>next";
    let cell = text_cell(raw, 20, "---");
    assert_eq!(cell.height(), 2);
    assert_eq!(row_text(&cell, 0).trim_end(), "a | b");
    assert_eq!(
        cell.locate(2 + 2),
        cell.locate(2 + 3),
        "backslash and pipe: one drawn pipe"
    );
    // The tag `<br>` is file offsets 6..10.
    assert_eq!(cell.locate(2 + 7).0, 0, "inside <br>: at the end of row 0");
    assert_eq!(cell.locate(2 + 10), (1, 0), "after the tag: the next row");
    assert_eq!(cell.col_at(1, 0), 2 + 10);
}

#[test]
fn an_empty_cell_is_one_blank_row() {
    let cell = text_cell("", 8, "---");
    assert_eq!(cell.height(), 1);
    assert_eq!(row_text(&cell, 0), " ".repeat(8));
    assert_eq!(cell.locate(2), (0, 0));
    assert_eq!(cell.col_at(0, 5), 2, "clamped into the (empty) text");
}

#[test]
fn wide_characters_are_padded_by_display_width() {
    let cell = text_cell("你好世界 ok", 12, "---");
    let row = cell.row(0);
    assert_eq!(crate::md_table::wrap::text_width(row.chars()), 12, "{:?}", row.chars());
    assert_eq!(cell.locate(2 + 2), (0, 4), "the third character starts at column 4");
}
