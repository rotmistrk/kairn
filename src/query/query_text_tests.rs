// Marker for mcp-lint: #[cfg(test)]
use super::fixture::{rows, staff_row};

fn one(text: &str) -> String {
    rows(text)[0][0].clone()
}

#[test]
fn substitution_swaps_words_with_groups_and_alternate_delimiters() {
    assert_eq!(
        one(r"select $name ~ s/(\w+)\s+(\w+)/\2, \1/ where $id == 0"),
        "Smith, Alice"
    );
    assert_eq!(one("select $joined ~ s|-|/|g where $id == 0"), "2021/01/01");
    assert_eq!(
        one("select $joined ~ s#-#/# where $id == 0"),
        "2021/01-01",
        "first match only without g"
    );
}

#[test]
fn replacement_groups_named_and_escaped() {
    assert_eq!(
        one(r"select $name ~ s/(?P<first>\w+) (?P<last>.+)/\{last}, \{first}/ where $id == 0"),
        "Smith, Alice"
    );
    assert_eq!(one(r"select $name ~ s/ /\t/ where $id == 0"), "Alice\tSmith");
    assert_eq!(one(r"select $name ~ s/Alice/$1 & \\/ where $id == 0"), "$1 & \\ Smith");
    assert_eq!(
        one(r"select $name ~ s/(A)(l)?(x)?/<\3|\2>/ where $id == 0"),
        "<|l>ice Smith",
        "unmatched group is empty"
    );
}

#[test]
fn sub_is_the_function_form_and_g_replaces_all() {
    assert_eq!(one(r#"select sub($name, /i/, "I") where $id == 0"#), "AlIce Smith");
    assert_eq!(
        one(r#"select sub($name, /[aeiou]/, "_", "g") where $id == 0"#),
        "Al_c_ Sm_th"
    );
    assert_eq!(one(r#"select sub($name, /ALICE/i, "x") where $id == 0"#), "x Smith");
}

#[test]
fn a_substitution_result_can_be_compared_in_parentheses() {
    let r = rows(r#"select $id where ($name ~ s/ //g) == "AliceSmith""#);
    assert!(!r.is_empty());
    assert!(r
        .iter()
        .all(|row| staff_row(row[0].parse().unwrap_or(1))[1] == "Alice Smith"));
}

#[test]
fn string_functions() {
    assert_eq!(one("select len($name) where $id == 0"), "11");
    assert_eq!(one("select lower($name) where $id == 0"), "alice smith");
    assert_eq!(one("select upper($dept) where $id == 0"), "ENG");
    assert_eq!(one("select num(\"12\") + 1 where $id == 0"), "13");
    assert_eq!(one("select str($age) where $id == 0"), "20");
    assert_eq!(one("select trim(\"  a b  \") where $id == 0"), "a b");
    assert_eq!(one("select ltrim(\"00042\", \"0\") where $id == 0"), "42");
    assert_eq!(one("select rtrim(\"x--\", \"-\") where $id == 0"), "x");
}

#[test]
fn math_and_unit_functions() {
    assert_eq!(one("select abs(-4.5) where $id == 0"), "4.5");
    assert_eq!(one("select sqrt(144) where $id == 0"), "12");
    assert_eq!(one("select round(3.14159, 2) where $id == 0"), "3.14");
    assert_eq!(one("select round(2.5) where $id == 0"), "3");
    assert_eq!(one("select floor(-1.5), ceil(-1.5) where $id == 0"), "-2");
    assert_eq!(rows("select floor(-1.5), ceil(-1.5) where $id == 0")[0][1], "-1");
    assert_eq!(
        rows("select KiB(2048), MiB(3145728), GiB(1073741824), TiB(1099511627776) where $id == 0")[0],
        ["2", "3", "1", "1"]
    );
}

#[test]
fn string_literals_take_the_documented_escapes() {
    assert_eq!(one(r#"select "a\"b\\c\td" where $id == 0"#), "a\"b\\c\td");
}

#[test]
fn the_sub_function_on_an_empty_cell_stays_empty() {
    assert_eq!(one(r#"select sub($note, /x/, "y") where $id == 0"#), "");
}
