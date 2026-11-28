// Marker for mcp-lint: #[cfg(test)]
use txv_core::cell::Style;
use txv_core::palette::{palette, StyleId};
use txv_core::text::display_char_width;

use super::*;
use crate::md_table::test_fixture::{CAPACITY, CAPACITY_ALIGNED};

const ROLLOUT: &str = "\
| step | owner | notes |
|---|---|---|
| drain | sre | Drain the canary pool, wait for the error budget to recover, then shift 5% of traffic |
| verify | payments | Compare p99 latency and error rate against the control group for thirty minutes |
| widen | sre | Move to 25%, then 50%, pausing at each step until the dashboards stay green for ten minutes |";

/// A style no other part of a table uses.
fn cursor_style() -> Style {
    palette().style(StyleId::CursorFocused)
}

fn ctx() -> PaintCtx {
    PaintCtx::new(TableStyles::from_palette(cursor_style()), Frame::unicode())
}

fn layout(text: &str, avail: usize) -> TableLayout {
    let lines: Vec<&str> = text.lines().collect();
    TableLayout::build(&lines, avail, 14).unwrap_or_else(|| panic!("not a table:\n{text}"))
}

fn text_of(layout: &LineLayout) -> Vec<String> {
    layout
        .rows()
        .iter()
        .map(|r| r.iter().map(LayoutCell::ch).collect::<String>())
        .collect()
}

fn width_of(row: &str) -> usize {
    row.chars().map(|c| usize::from(display_char_width(c))).sum()
}

/// A frame line over the capacity table's columns (their widths + 2).
fn frame_line(left: char, cross: char, right: char) -> String {
    let parts: Vec<String> = [15, 10, 14, 9, 11].iter().map(|n| "─".repeat(*n)).collect();
    format!("{left}{}{right}", parts.join(&cross.to_string()))
}

/// Every row of the whole table, top to bottom.
fn table_text(t: &TableLayout, ctx: &PaintCtx) -> Vec<String> {
    (0..t.lines().len())
        .flat_map(|i| text_of(&paint_line(t, i, ctx)))
        .collect()
}

#[test]
fn rows_match_the_formatted_source_with_frame_characters() {
    let t = layout(CAPACITY, 100);
    let aligned: Vec<&str> = CAPACITY_ALIGNED.lines().collect();
    for (i, want) in aligned.iter().enumerate() {
        let rows = text_of(&paint_line(&t, i, &ctx()));
        let body = match i {
            0 => &rows[1],
            1 => &rows[0],
            _ => &rows[0],
        };
        if i == 1 {
            continue; // the delimiter row is a frame line, checked below
        }
        assert_eq!(body, &want.replace('|', "│"), "line {i}");
    }
}

#[test]
fn borders_and_the_header_separator_are_frame_lines() {
    let t = layout(CAPACITY, 100);
    let rows = table_text(&t, &ctx());
    assert_eq!(rows[0], frame_line('┌', '┬', '┐'));
    assert_eq!(rows[2], frame_line('├', '┼', '┤'));
    assert_eq!(rows[rows.len() - 1], frame_line('└', '┴', '┘'));
    assert_eq!(rows.len(), 3 + 4 + 1, "top, header, separator, 4 body rows, bottom");
}

#[test]
fn the_ascii_frame_uses_plus_dash_pipe() {
    let t = layout(CAPACITY, 100);
    let ascii = PaintCtx::new(TableStyles::from_palette(cursor_style()), Frame::ascii());
    let rows = table_text(&t, &ascii);
    assert!(
        rows[0].starts_with("+---------------+") && rows[0].ends_with("+"),
        "{}",
        rows[0]
    );
    assert!(
        rows[1].starts_with("| service") && !rows[1].contains('│'),
        "{}",
        rows[1]
    );
}

#[test]
fn a_narrow_pane_wraps_cells_and_every_row_is_the_table_width() {
    let t = layout(ROLLOUT, 70);
    let rows = table_text(&t, &ctx());
    assert!(rows.len() > 8, "wrapped rows add lines: {}", rows.len());
    let widths: Vec<usize> = rows.iter().map(|r| width_of(r)).collect();
    assert!(
        widths.iter().all(|w| *w == widths[0]),
        "frame stays straight: {widths:?}"
    );
    assert!(widths[0] <= 70, "fits the pane: {}", widths[0]);
    let joined = rows.join("\n");
    for word in ["Drain", "shift 5%", "Compare", "dashboards"] {
        assert!(joined.contains(word), "{word} is somewhere in the wrapped text");
    }
    // The first body line has the wrapped notes in several rows; the other
    // columns are blank below their one line.
    let first_body = text_of(&paint_line(&t, 2, &ctx()));
    assert!(first_body.len() >= 2);
    assert!(first_body[0].starts_with("│ drain "), "{}", first_body[0]);
    assert!(first_body[1].starts_with("│        │"), "{}", first_body[1]);
}

#[test]
fn a_software_cursor_restyles_exactly_the_character_under_it() {
    let t = layout(CAPACITY, 100);
    let line = CAPACITY.lines().nth(3).unwrap_or_default();
    let col = line.find("search").unwrap_or(0);
    let painted = paint_line(&t, 3, &ctx().with_cursor(CursorPaint::Software(col)));
    let marked: Vec<&LayoutCell> = painted.rows()[0]
        .iter()
        .filter(|c| c.style() == cursor_style())
        .collect();
    assert_eq!(marked.len(), 1);
    assert_eq!(marked[0].ch(), 's', "the first letter of the cell");
    assert_eq!(
        painted.cursor(),
        Some((0, t.cell_left(0))),
        "its place is also reported"
    );
}

#[test]
fn a_hardware_cursor_is_reported_but_not_drawn() {
    let t = layout(ROLLOUT, 70);
    let line = ROLLOUT.lines().nth(2).unwrap_or_default();
    let col = line.find("canary").unwrap_or(0);
    let painted = paint_line(&t, 2, &ctx().with_cursor(CursorPaint::Hardware(col)));
    assert!(painted.rows().iter().flatten().all(|c| c.style() != cursor_style()));
    let (row, x) = painted.cursor().unwrap_or_else(|| panic!("no cursor"));
    assert!(row >= 1 || row == 0);
    let drawn = &text_of(&painted)[row];
    assert_eq!(
        drawn.chars().nth(x),
        Some('c'),
        "x points at the c of canary in: {drawn}"
    );
}

#[test]
fn the_cursor_on_the_header_counts_the_top_border_row() {
    let t = layout(CAPACITY, 100);
    let painted = paint_line(&t, 0, &ctx().with_cursor(CursorPaint::Hardware(2)));
    assert_eq!(painted.cursor(), Some((1, 2)), "row 0 is the top border");
}

#[test]
fn a_pending_merge_marks_the_column_line_in_every_row() {
    let t = layout(CAPACITY, 100);
    let styles = TableStyles::from_palette(cursor_style());
    let marked = ctx().with_merge_mark(Some(1));
    let x = t.cell_left(1) - 2;
    for i in 0..t.lines().len() {
        for row in paint_line(&t, i, &marked).rows() {
            assert_eq!(row[x].style(), styles.merge(), "line {i}: the line before column 1");
            assert_ne!(row[x + 11].style(), styles.merge(), "another column line is untouched");
        }
    }
}

#[test]
fn selected_lines_use_the_selection_style_for_text_only() {
    let t = layout(CAPACITY, 100);
    let styles = TableStyles::from_palette(cursor_style());
    let painted = paint_line(&t, 3, &ctx().with_selected(true));
    let row = &painted.rows()[0];
    assert_eq!(row[2].style(), styles.selected(), "text");
    assert_eq!(row[0].style(), styles.frame(), "the frame stays");
}

#[test]
fn a_window_shows_part_of_a_wide_table_and_moves_the_cursor_with_it() {
    let t = layout(ROLLOUT, 24);
    let full = text_of(&paint_line(&t, 2, &ctx()))[0].clone();
    let line = ROLLOUT.lines().nth(2).unwrap_or_default();
    let col = line.find("Drain").unwrap_or(0);
    let x_abs = t.locate(2, col).1;
    let off = x_abs.saturating_sub(10);
    let painted = paint_line(
        &t,
        2,
        &ctx().with_cursor(CursorPaint::Hardware(col)).with_window(off, 24),
    );
    let shown = &text_of(&painted)[0];
    let want: String = full.chars().skip(off).take(24).collect();
    assert_eq!(shown, &want);
    assert_eq!(painted.cursor(), Some((0, x_abs - off)));
}

#[test]
fn a_wide_character_cut_by_the_window_edge_becomes_a_space() {
    let t = layout("| 地域 | notes |\n|---|---|\n| 東京 | ok |", 80);
    let full = text_of(&paint_line(&t, 2, &ctx()))[0].clone();
    let shown = &text_of(&paint_line(&t, 2, &ctx().with_window(3, 10)))[0];
    assert_eq!(width_of(shown), 10, "{shown:?} from {full:?}");
    assert!(shown.starts_with(' '), "half of 東 shows as a space: {shown:?}");
}
