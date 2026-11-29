// Marker for mcp-lint: #[cfg(test)]
use super::sort_args::SortArgs;

#[test]
fn no_arguments_sorts_the_cursor_column_ascending() {
    let args = SortArgs::parse("").expect("parse");
    assert_eq!(args.column(), None);
    assert!(!args.descending());
}

#[test]
fn a_column_number_counts_from_one() {
    assert_eq!(SortArgs::parse("3").expect("parse").column(), Some(2));
}

#[test]
fn direction_and_column_come_in_any_order() {
    let a = SortArgs::parse("desc 2").expect("parse");
    let b = SortArgs::parse("2 desc").expect("parse");
    assert_eq!(a, b);
    assert!(a.descending());
    assert!(!SortArgs::parse("2 desc asc").expect("parse").descending());
}

#[test]
fn nonsense_is_an_error_naming_the_word() {
    for bad in ["0", "x", "-1"] {
        let err = SortArgs::parse(bad).expect_err(bad);
        assert!(err.contains(bad), "{err}");
    }
}
