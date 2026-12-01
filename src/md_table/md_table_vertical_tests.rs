// Marker for mcp-lint: #[cfg(test)]
use super::table_layout::TableLayout;
use super::vertical::vertical_move;

const TABLE: [&str; 5] = [
    "| Step | What happens |",
    "|--|--|",
    "| 1 | Drain the node pool and wait until every pod has been rescheduled elsewhere |",
    "| 2 | Roll |",
    "| 3 | Verify the dashboards |",
];

fn layout() -> TableLayout {
    TableLayout::build(&TABLE, 30, 14).expect("layout")
}

#[test]
fn down_inside_a_wrapped_cell_stays_on_the_same_file_line() {
    let l = layout();
    let (line, col) = vertical_move(&l, 2, 8, true, None)
        .map(|(a, b, _)| (a, b))
        .expect("down");
    assert_eq!(line, 2);
    assert!(col > 8, "moved on in the text, got {col}");
}

#[test]
fn down_from_the_last_wrapped_row_goes_to_the_next_table_line() {
    let l = layout();
    let (mut line, mut col) = (2, 8);
    for _ in 0..20 {
        let Some((a, b, _)) = vertical_move(&l, line, col, true, None) else {
            break;
        };
        (line, col) = (a, b);
        if line != 2 {
            break;
        }
    }
    assert_eq!(line, 3);
}

#[test]
fn down_from_the_header_skips_the_delimiter_row() {
    let l = layout();
    assert_eq!(vertical_move(&l, 0, 2, true, None).map(|p| p.0), Some(2));
}

#[test]
fn up_from_the_first_body_row_goes_to_the_header() {
    let l = layout();
    assert_eq!(vertical_move(&l, 2, 2, false, None).map(|p| p.0), Some(0));
}

#[test]
fn up_from_a_row_lands_on_the_last_wrapped_row_of_the_one_above() {
    let l = layout();
    let (line, col) = vertical_move(&l, 3, 8, false, None)
        .map(|(a, b, _)| (a, b))
        .expect("up");
    assert_eq!(line, 2);
    assert!(col > 20, "on a later wrapped row, got {col}");
}

#[test]
fn there_is_no_move_past_the_ends() {
    let l = layout();
    assert_eq!(vertical_move(&l, 0, 2, false, None), None);
    let mut at = (4, 2);
    for _ in 0..10 {
        match vertical_move(&l, at.0, at.1, true, None) {
            Some((a, b, _)) => at = (a, b),
            None => break,
        }
    }
    assert_eq!(at.0, 4);
    assert_eq!(vertical_move(&l, at.0, at.1, true, None), None);
}

#[test]
fn the_aim_survives_a_short_row() {
    let rows = [
        "| a | b |",
        "|--|--|",
        "| long text here | z |",
        "| s | y |",
        "| long text here | w |",
    ];
    let l = TableLayout::build(&rows, 100, 14).expect("layout");
    let start = rows[2].find("here").unwrap_or(0) + 2;
    let (line, col, x) = vertical_move(&l, 2, start, true, None).expect("to the short row");
    assert_eq!(line, 3);
    assert!(col < start, "clipped to the short cell");
    let (line, col, _) = vertical_move(&l, line, col, true, Some(x)).expect("on");
    assert_eq!((line, col), (4, start), "back where the move began");
}
