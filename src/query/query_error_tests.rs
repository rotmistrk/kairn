// Marker for mcp-lint: #[cfg(test)]
use super::fixture::select;

fn error_of(text: &str) -> (usize, String) {
    match select(text) {
        Ok(_) => panic!("{text} should fail"),
        Err(e) => (e.pos(), e.message().to_string()),
    }
}

#[test]
fn unknown_columns_say_which_and_where() {
    let (pos, msg) = error_of("select $id, $nope");
    assert_eq!(pos, 12);
    assert!(msg.contains("nope"), "{msg}");
    let (_, msg) = error_of("select $99");
    assert!(msg.contains("7 columns"), "{msg}");
    assert!(error_of("select $0").1.contains("No column"));
}

#[test]
fn syntax_errors_point_at_the_problem() {
    assert_eq!(error_of("select $id where").0, 16);
    assert!(error_of("select $id +").1.contains("ends too early"));
    assert!(error_of("select ($id").1.contains("Missing )"));
    assert!(error_of("select $id garbage").1.contains("Unexpected text"));
    assert!(error_of("select $id order $age").1.contains("'by'"));
    assert!(error_of("select $id limit x").1.contains("whole number"));
}

#[test]
fn strings_regexes_and_escapes_are_checked() {
    assert!(error_of("select \"abc").1.contains("Unterminated"));
    assert!(error_of(r#"select "a\qb""#).1.contains("Unknown escape"));
    assert!(error_of("select $id where $name ~ /(/")
        .1
        .contains("regular expression"));
    assert!(error_of("select $id where $name ~ /abc").1.contains("closing"));
    assert!(error_of("select $id where $name ~ /a/x").1.contains("flag"));
    assert!(error_of("select $id where $name ~ 5").1.contains("needs"));
    assert!(error_of("select /abc/").1.contains("~"));
}

#[test]
fn substitutions_are_checked() {
    assert!(error_of(r"select $name ~ s/a/\q/").1.contains("Unknown escape"));
    assert!(error_of(r"select $name ~ s/(a)/\2/").1.contains("no group 2"));
    assert!(error_of(r"select $name ~ s/a/\{x}/").1.contains("named x"));
    assert!(error_of("select $name !~ s/a/b/").1.contains("!~"));
}

#[test]
fn functions_are_checked() {
    assert!(error_of("select nosuch($id)").1.contains("Unknown function"));
    assert!(error_of("select abs()").1.contains("takes 1 arguments"));
    assert!(error_of("select round($id, 1, 2)").1.contains("1 to 2"));
    assert!(error_of("select first(0, $id)").1.contains("whole number"));
    assert!(error_of("select $id as").1.contains("name"));
    assert!(error_of("select name").1.contains("Unknown name"));
}

#[test]
fn order_by_and_ranges_are_checked() {
    assert!(error_of("select $id order by 3").1.contains("1 columns"));
    assert!(error_of("select $id order by 0").1.contains("from 1"));
    assert!(error_of("select $5..2").1.contains("goes up"));
    assert!(error_of("select $2..99").1.contains("1 to 7"));
}

#[test]
fn duplicate_generated_names_ask_for_an_alias() {
    let (_, msg) = error_of("select first(2, $id), first(2, $age)");
    assert!(msg.contains("first.1") && msg.contains("as"), "{msg}");
    assert!(select("select first(2, $id), first(2, $age) as other").is_ok());
}
