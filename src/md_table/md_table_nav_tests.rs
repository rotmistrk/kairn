// Marker for mcp-lint: #[cfg(test)]
use super::cell_nav::{cell_end, cell_start, next_cell, prev_cell, row_above, row_below, step_left, step_right};

const ROW: &str = "| billing-api | dana | $1,200 |";

#[test]
fn next_cell_walks_a_row_then_drops_to_the_next() {
    assert_eq!(next_cell(2, 0, 3, 5), Some((2, 1)));
    assert_eq!(next_cell(2, 2, 3, 5), Some((3, 0)));
    assert_eq!(next_cell(4, 2, 3, 5), None);
}

#[test]
fn next_cell_skips_the_delimiter_row() {
    assert_eq!(next_cell(0, 2, 3, 5), Some((2, 0)));
    assert_eq!(next_cell(1, 0, 3, 5), Some((2, 0)));
    assert_eq!(next_cell(0, 0, 3, 2), Some((0, 1)));
    assert_eq!(next_cell(0, 2, 3, 2), None);
}

#[test]
fn prev_cell_walks_back_over_the_delimiter_row() {
    assert_eq!(prev_cell(3, 2, 3), Some((3, 1)));
    assert_eq!(prev_cell(3, 0, 3), Some((2, 2)));
    assert_eq!(prev_cell(2, 0, 3), Some((0, 2)));
    assert_eq!(prev_cell(0, 0, 3), None);
    assert_eq!(prev_cell(1, 1, 3), Some((0, 2)));
}

#[test]
fn rows_above_and_below_skip_the_delimiter() {
    assert_eq!(row_below(0, 6), Some(2));
    assert_eq!(row_below(5, 6), None);
    assert_eq!(row_above(2), Some(0));
    assert_eq!(row_above(0), None);
    assert_eq!(row_above(4), Some(3));
}

#[test]
fn cell_bounds_are_the_text_not_the_padding() {
    assert_eq!(cell_start(ROW, 0), 2);
    assert_eq!(cell_end(ROW, 0), 13);
    assert_eq!(cell_start(ROW, 2), 23);
    assert_eq!(cell_end(ROW, 9), 29);
}

#[test]
fn step_right_in_normal_mode_stops_on_the_last_character() {
    assert_eq!(step_right(ROW, 3, false), Some(4));
    assert_eq!(step_right(ROW, 12, false), Some(16));
    assert_eq!(step_right(ROW, 28, false), None);
}

#[test]
fn step_right_in_insert_mode_may_sit_after_the_text() {
    assert_eq!(step_right(ROW, 12, true), Some(13));
    assert_eq!(step_right(ROW, 13, true), Some(16));
}

#[test]
fn step_left_crosses_into_the_previous_cell() {
    assert_eq!(step_left(ROW, 5, false), Some(4));
    assert_eq!(step_left(ROW, 16, false), Some(12));
    assert_eq!(step_left(ROW, 16, true), Some(13));
    assert_eq!(step_left(ROW, 2, false), None);
}

#[test]
fn steps_over_an_empty_cell_land_on_it() {
    let row = "| a |  | c |";
    let into = step_right(row, 2, false).expect("empty cell");
    assert_eq!(into, 7);
    assert_eq!(step_right(row, into, false), Some(9));
    assert_eq!(step_left(row, 9, false), Some(7));
}
