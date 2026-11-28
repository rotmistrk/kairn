// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::md_table::test_fixture::CAPACITY;

/// A rollout plan with a long notes column.
const ROLLOUT: &str = "\
| step | owner | notes |
|---|---|---|
| drain | sre | Drain the canary pool, wait for the error budget to recover, then shift 5% of traffic |
| verify | payments | Compare p99 latency and error rate against the control group for thirty minutes |
| widen | sre | Move to 25%, then 50%, pausing at each step until the dashboards stay green for ten minutes |
| finish | sre | Shift the remaining traffic and retire the old pool after a final review of the incident log |";

fn lines_of(text: &str) -> Vec<&str> {
    text.lines().collect()
}

fn layout(text: &str, avail: usize) -> TableLayout {
    TableLayout::build(&lines_of(text), avail, 14).unwrap_or_else(|| panic!("not a table:\n{text}"))
}

#[test]
fn a_wide_pane_keeps_natural_widths_and_one_row_per_line() {
    let t = layout(CAPACITY, 100);
    assert_eq!(t.widths(), &[13, 8, 12, 7, 9]);
    assert_eq!(t.width(), 13 + 8 + 12 + 7 + 9 + 16);
    assert!(t.lines().iter().all(|l| l.height() == 1));
    let kinds: Vec<LineKind> = t.lines().iter().map(TableLine::kind).collect();
    assert_eq!(kinds[..3], [LineKind::Header, LineKind::Delimiter, LineKind::Body]);
    assert_eq!(kinds.len(), 6);
}

#[test]
fn a_narrow_pane_wraps_the_long_text_column_only() {
    let t = layout(ROLLOUT, 70);
    assert!(t.width() <= 70, "fits: {}", t.width());
    let w = t.widths();
    assert_eq!((w[0], w[1]), (6, 8), "short columns keep their natural width");
    assert!(w[2] >= 14, "notes stays at least the minimum: {w:?}");
    let heights: Vec<usize> = t.lines().iter().map(TableLine::height).collect();
    assert_eq!(heights[0], 1, "header");
    assert_eq!(heights[1], 1, "delimiter row");
    assert!(heights[2..].iter().all(|h| *h >= 2), "long notes wrap: {heights:?}");
    assert!(heights[2..].iter().all(|h| *h <= 8), "{heights:?}");
}

#[test]
fn columns_at_their_minimum_overflow_the_pane() {
    let t = layout(ROLLOUT, 24);
    assert_eq!(t.widths()[2], 14, "notes stopped at the minimum");
    assert!(t.width() > 24, "the table is wider than the pane: {}", t.width());
}

#[test]
fn cell_left_is_after_the_border_and_a_space() {
    let t = layout(CAPACITY, 100);
    assert_eq!(t.cell_left(0), 2);
    assert_eq!(t.cell_left(1), 2 + 13 + 3);
    assert_eq!(t.cell_left(4), 2 + (13 + 8 + 12 + 7) + 4 * 3);
}

#[test]
fn every_file_position_has_a_screen_position_and_comes_back() {
    let text = ROLLOUT;
    let t = layout(text, 60);
    for (idx, line) in text.lines().enumerate() {
        for col in 0..=line.chars().count() {
            let (row, x) = t.locate(idx, col);
            assert!(row < t.lines()[idx].height().max(1), "line {idx} col {col}: row {row}");
            let back = t.col_at(idx, row, x);
            assert_eq!(t.locate(idx, back), (row, x), "line {idx} col {col} -> {back}");
        }
    }
}

#[test]
fn text_positions_round_trip_exactly() {
    let t = layout(ROLLOUT, 60);
    let line = ROLLOUT.lines().nth(2).unwrap_or_default();
    let notes_start = line.find("Drain").unwrap_or(0);
    let notes_chars = line.chars().count() - 2 - notes_start; // up to the closing " |"
    for col in notes_start..notes_start + notes_chars {
        if line.chars().nth(col) == Some(' ') {
            continue; // a space at a wrap point shares a position with the row end
        }
        let (row, x) = t.locate(2, col);
        assert_eq!(t.col_at(2, row, x), col, "col {col} ({row},{x})");
    }
}

#[test]
fn the_cursor_on_the_delimiter_row_goes_to_the_start_of_its_column() {
    let t = layout(CAPACITY, 100);
    let delimiter = CAPACITY.lines().nth(1).unwrap_or_default();
    let col = delimiter.find("|---|---|---").map_or(0, |i| i + 5);
    let (row, x) = t.locate(1, col);
    assert_eq!(row, 0);
    assert!(x == t.cell_left(1) || x == t.cell_left(2), "x {x}");
}

#[test]
fn short_lines_get_empty_cells_and_long_ones_are_cut_to_the_table() {
    let text = "| a | b |\n|---|---|\n| only |\n| 1 | 2 | 3 |";
    let t = layout(text, 80);
    assert_eq!(t.widths().len(), 3);
    assert_eq!(t.lines()[2].cells().len(), 3, "padded with empty cells");
    // Past the last real cell of the short line: the end of the line.
    assert_eq!(
        t.col_at(2, 0, t.cell_left(2)),
        text.lines().nth(2).map_or(0, |l| l.chars().count())
    );
}

#[test]
fn things_that_are_not_tables_are_refused() {
    assert!(TableLayout::build(&["| a | b |", "|---|"], 80, 14).is_none());
    assert!(TableLayout::build(&["just text"], 80, 14).is_none());
}
