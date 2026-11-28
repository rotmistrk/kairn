// Marker for mcp-lint: #[cfg(test)]
use super::align::Align;
use super::find::{find_tables, table_at};
use super::split::split_row;
use super::table::{parse_delimiter, MdTable};
use super::test_fixture::runbook;

fn cells(line: &str) -> Vec<String> {
    split_row(line)
}

#[test]
fn outer_pipes_are_optional() {
    let want = vec!["billing-api", "12", "$1,200"];
    assert_eq!(cells("| billing-api | 12 | $1,200 |"), want);
    assert_eq!(cells("billing-api | 12 | $1,200"), want);
    assert_eq!(cells("| billing-api | 12 | $1,200"), want);
    assert_eq!(cells("billing-api | 12 | $1,200 |"), want);
}

#[test]
fn escaped_pipes_stay_inside_the_cell() {
    assert_eq!(cells(r"| a \| b | c |"), vec![r"a \| b", "c"]);
    // GFM needs the escape in code spans too; unescaped it splits.
    assert_eq!(cells(r"| `x \| y` | z |"), vec![r"`x \| y`", "z"]);
    assert_eq!(cells("| `x | y` | z |"), vec!["`x", "y`", "z"]);
}

#[test]
fn empty_and_blank_cells() {
    assert_eq!(cells("| a |  | c |"), vec!["a", "", "c"]);
    assert_eq!(cells("|   |   |"), vec!["", ""]);
}

#[test]
fn delimiter_rows_give_alignments() {
    let want = Some(vec![Align::Default, Align::Left, Align::Right, Align::Center]);
    assert_eq!(parse_delimiter("|---|:--|--:|:-:|"), want);
    assert_eq!(parse_delimiter("| --- | :--- | ---: | :---: |"), want);
    assert_eq!(parse_delimiter("--- | :-- | --: | :-:"), want);
}

#[test]
fn bad_delimiter_rows_are_not_tables() {
    assert_eq!(parse_delimiter("| :: | --- |"), None);
    assert_eq!(parse_delimiter("| x | --- |"), None);
    assert_eq!(parse_delimiter("---"), None, "a rule, not a delimiter row");
    assert_eq!(MdTable::parse(&["| a | b | c |", "|---|---|"]), None, "count differs");
}

#[test]
fn header_only_and_single_column_tables() {
    let t = MdTable::parse(&["| region | owner |", "|---|---|"]);
    assert!(t.is_some_and(|t| t.rows().is_empty()));
    let t = MdTable::parse(&["| step |", "|---|", "| drain |", "| shift |"]);
    assert!(t.is_some_and(|t| t.ncols() == 1 && t.rows().len() == 2));
}

#[test]
fn only_real_tables_are_found_in_the_runbook() {
    let doc = runbook(12);
    let lines: Vec<&str> = doc.lines().collect();
    assert!(lines.len() > 400, "runbook has {} lines", lines.len());
    let tables = find_tables(&lines);
    assert_eq!(
        tables.len(),
        24,
        "two tables per section, none from code, quotes or lists"
    );
    for r in &tables {
        let header = lines[r.start];
        assert!(
            header.starts_with("| service") || header.starts_with("locale"),
            "{header}"
        );
        assert!(r.len() == 6 || r.len() == 5, "rows of {header}: {}", r.len());
    }
}

#[test]
fn a_table_right_after_a_paragraph_line_starts_at_its_header() {
    let doc = runbook(1);
    let lines: Vec<&str> = doc.lines().collect();
    let para = lines
        .iter()
        .position(|l| l.starts_with("Capacity for region"))
        .unwrap_or_else(|| panic!("no capacity paragraph"));
    let table = table_at(&lines, para + 3).unwrap_or_else(|| panic!("no table after the paragraph"));
    assert_eq!(table.start, para + 1);
    assert!(table_at(&lines, para).is_none());
    assert_eq!(lines[table.end], "", "ends at the blank line");
}

#[test]
fn table_ends_at_a_line_without_a_pipe() {
    let lines = ["| a | b |", "|---|---|", "| 1 | 2 |", "## Next section", "| 3 | 4 |"];
    assert_eq!(find_tables(&lines), vec![0..3]);
}
