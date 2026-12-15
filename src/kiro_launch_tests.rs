// Marker for mcp-lint: #[cfg(test)]
//! `--name` in `M-x kiro`.

use super::*;

#[test]
fn no_name_leaves_the_arguments_alone() {
    assert_eq!(
        split_name(&["--agent=x", "--tui"]),
        Ok((None, vec!["--agent=x", "--tui"]))
    );
    assert_eq!(split_name(&[]), Ok((None, vec![])));
}

#[test]
fn both_spellings_give_the_name_and_drop_the_tokens() {
    assert_eq!(
        split_name(&["--agent=x", "--name=review", "--tui"]),
        Ok((Some("review".to_string()), vec!["--agent=x", "--tui"]))
    );
    assert_eq!(
        split_name(&["--name", "review", "--agent=x"]),
        Ok((Some("review".to_string()), vec!["--agent=x"]))
    );
}

#[test]
fn the_last_name_wins() {
    let (name, _) = split_name(&["--name=a", "--name=b"]).unwrap_or_default();
    assert_eq!(name.as_deref(), Some("b"));
}

#[test]
fn a_name_needs_a_value() {
    assert!(split_name(&["--name"]).is_err());
    assert!(split_name(&["--name="]).is_err());
    assert!(
        split_name(&["--name", "--tui"]).is_err(),
        "the next option is not a value"
    );
}

#[test]
fn a_name_has_no_space_or_colon() {
    assert!(split_name(&["--name=a:b"]).is_err());
    assert!(split_name(&["--name=a b"]).is_err());
    assert!(split_name(&["--name=a-b_c.1"]).is_ok());
}

#[test]
fn the_title_is_kiro_colon_name() {
    assert_eq!(title_for("review"), "Kiro:review");
}
