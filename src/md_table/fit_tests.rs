// Marker for mcp-lint: #[cfg(test)]
use super::*;

/// service, replicas, monthly cost, p99 ms, owner, notes
const NATURAL: [usize; 6] = [13, 8, 12, 7, 9, 70];
const RIGID: [bool; 6] = [false, true, true, true, false, false];

#[test]
fn a_table_that_fits_keeps_natural_widths() {
    let need = table_width(&NATURAL);
    assert_eq!(fit_widths(&NATURAL, &RIGID, need, 14), NATURAL.to_vec());
    assert_eq!(fit_widths(&NATURAL, &RIGID, need + 40, 14), NATURAL.to_vec());
}

#[test]
fn the_widest_text_column_shrinks_first() {
    let need = table_width(&NATURAL);
    let widths = fit_widths(&NATURAL, &RIGID, need - 30, 14);
    assert_eq!(
        widths,
        vec![13, 8, 12, 7, 9, 40],
        "only the 70-wide notes column gave up width"
    );
    assert_eq!(table_width(&widths), need - 30);
}

#[test]
fn columns_shrink_together_when_the_widest_reaches_the_next_one() {
    // 20 and 30 wide: the 30 shrinks to 20, then both shrink one at a time.
    let widths = fit_widths(&[20, 30], &[false, false], 3 * 2 + 1 + 40, 4);
    assert_eq!(widths, vec![20, 20]);
    let widths = fit_widths(&[20, 30], &[false, false], 3 * 2 + 1 + 36, 4);
    assert_eq!(widths.iter().sum::<usize>(), 36);
    assert!(widths[0].abs_diff(widths[1]) <= 1, "{widths:?}");
}

#[test]
fn rigid_columns_never_shrink() {
    let widths = fit_widths(&NATURAL, &RIGID, 30, 14);
    assert_eq!((widths[1], widths[2], widths[3]), (8, 12, 7));
}

#[test]
fn text_columns_stop_at_the_minimum_and_the_table_overflows() {
    let widths = fit_widths(&NATURAL, &RIGID, 40, 14);
    assert_eq!(
        widths,
        vec![13, 8, 12, 7, 9, 14],
        "13 and 9 were already under 14; notes stops at 14"
    );
    assert!(table_width(&widths) > 40, "too wide: the table scrolls sideways");
}

#[test]
fn a_narrow_column_is_not_widened_to_the_minimum() {
    // Room for 20: the wide column takes what is left, the narrow stays 3.
    assert_eq!(fit_widths(&[3, 50], &[false, false], 30, 14), vec![3, 20]);
    // No room: the wide column stops at the minimum, the narrow stays 3.
    assert_eq!(fit_widths(&[3, 50], &[false, false], 12, 14), vec![3, 14]);
}

#[test]
fn degenerate_tables() {
    assert!(fit_widths(&[], &[], 80, 14).is_empty());
    assert_eq!(fit_widths(&[5], &[false], 0, 14), vec![5]);
    assert_eq!(frame_overhead(0), 1);
    assert_eq!(table_width(&[3, 3]), 6 + 7);
}
