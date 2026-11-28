// Marker for mcp-lint: #[cfg(test)]
use txv_core::text::display_width;

use super::doc_format::{MdFormat, Scope};
use super::find::find_tables;
use super::test_apply::apply;
use super::test_fixture::{runbook, CAPACITY, CAPACITY_ALIGNED, LOCALES};

fn fmt_all(text: &str) -> String {
    apply(text, &MdFormat::of(text, Scope::All, (0, 0)))
}

#[test]
fn content_decides_alignment_without_markers() {
    // Text left; integers and $ amounts right; decimals on the point,
    // with the integer 8 placed as if it ended at the point.
    assert_eq!(fmt_all(CAPACITY), CAPACITY_ALIGNED);
}

#[test]
fn explicit_markers_win_and_wide_characters_line_up() {
    let out = fmt_all(LOCALES);
    let lines: Vec<&str> = out.lines().collect();
    let widths: Vec<u16> = lines.iter().map(|l| display_width(l, 1)).collect();
    assert!(
        widths.iter().all(|w| *w == widths[0]),
        "display widths {widths:?}:\n{out}"
    );
    assert_eq!(lines[1], "| :----- | :--------: | ------: | ----- |");
    assert!(
        lines[3].starts_with("| zh-CN  |    你好    |"),
        "left, centered:\n{out}"
    );
    assert!(
        lines[2].contains("|   ✅ ok | 12.5  |"),
        "right; decimals on the point:\n{out}"
    );
    assert!(lines[3].ends_with("| 30    |"), "{out}");
    assert!(lines[4].ends_with("| 41.75 |"), "{out}");
}

#[test]
fn one_text_cell_makes_a_column_text_and_empty_cells_do_not() {
    let out =
        fmt_all("| host | load | errors |\n|---|---|---|\n| a1 | 0.25 | 3 |\n| b2 | n/a |  |\n| c3 | 1.5 | 120 |");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[3], "| b2   | n/a  |        |", "n/a: load is text, left");
    assert_eq!(lines[2], "| a1   | 0.25 |      3 |", "errors stays numeric, right");
    assert_eq!(lines[4], "| c3   | 1.5  |    120 |");
}

#[test]
fn right_marker_on_decimals_still_lines_up_the_points() {
    let out = fmt_all("| item | price |\n|:--|--:|\n| coffee | $4.50 |\n| bagel | $12 |\n| tip | $0.125 |");
    let lines: Vec<&str> = out.lines().collect();
    let dots: Vec<Option<usize>> = lines[2..].iter().map(|l| l.find('.')).collect();
    assert_eq!(dots[0], dots[2], "points aligned:\n{out}");
    assert_eq!(lines[3], "| bagel  | $12     |", "{out}");
}

#[test]
fn short_rows_are_padded_and_long_rows_widen_the_table() {
    let text = "| step | owner |\n|---|---|\n| drain | sre |\n| verify |\n| shift | sre | 5% |";
    let fmt = MdFormat::of(text, Scope::All, (0, 0));
    assert_eq!(fmt.widened(), &[4]);
    let want = [
        "| step   | owner |     |",
        "| ------ | ----- | --- |",
        "| drain  | sre   |     |",
        "| verify |       |     |",
        "| shift  | sre   | 5%  |",
    ];
    assert_eq!(apply(text, &fmt), want.join("\n"));
}

#[test]
fn formatting_twice_changes_nothing_more() {
    let once = fmt_all(&runbook(10));
    assert!(MdFormat::of(&once, Scope::All, (0, 0)).edits().is_empty());
}

#[test]
fn lines_outside_tables_are_byte_identical() {
    let doc = runbook(10);
    let out = fmt_all(&doc);
    let before: Vec<&str> = doc.split('\n').collect();
    let after: Vec<&str> = out.split('\n').collect();
    assert_eq!(before.len(), after.len(), "line count kept");
    let tables = find_tables(&before);
    for (i, (b, a)) in before.iter().zip(&after).enumerate() {
        if !tables.iter().any(|r| r.contains(&i)) {
            assert_eq!(b, a, "line {i} outside a table changed");
        }
    }
    assert_ne!(doc, out, "the tables were formatted");
}

#[test]
fn crlf_and_missing_final_newline_are_kept() {
    let crlf = CAPACITY.replace('\n', "\r\n");
    let out = fmt_all(&crlf);
    assert_eq!(out, CAPACITY_ALIGNED.replace('\n', "\r\n"));
    assert!(!out.ends_with('\n'));
}

#[test]
fn cursor_stays_on_the_same_character_of_the_same_cell() {
    // Line 4 "| search | 4 | $380 | 120.25 | discovery |": the "2" of 120.25
    // is char 23; after formatting "120.25" starts at char 44.
    let fmt = MdFormat::of(CAPACITY, Scope::At(3), (3, 23));
    assert_eq!(fmt.cursor(), Some((3, 45)));
    // On the pipe after "search": end of the search cell (starts at 2).
    assert_eq!(MdFormat::of(CAPACITY, Scope::At(3), (3, 9)).cursor(), Some((3, 8)));
    // Delimiter row, third cell: start of that cell.
    assert_eq!(MdFormat::of(CAPACITY, Scope::At(1), (1, 9)).cursor(), Some((1, 29)));
}

#[test]
fn scope_at_formats_only_the_table_under_the_cursor() {
    let doc = format!("{CAPACITY}\n\nText between.\n\n{LOCALES}\n");
    let at_second = MdFormat::of(&doc, Scope::At(9), (9, 0));
    assert_eq!(at_second.tables(), 1);
    assert!(at_second.edits().iter().all(|(line, _, _)| *line >= 8));
    assert_eq!(MdFormat::of(&doc, Scope::At(7), (7, 0)).tables(), 0, "not in a table");
    assert_eq!(MdFormat::of(&doc, Scope::All, (0, 0)).tables(), 2);
}
