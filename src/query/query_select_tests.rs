// Marker for mcp-lint: #[cfg(test)]
use super::fixture::{first_column, rows, select, staff, staff_row, ROWS};

fn ids_where(test: impl Fn(&[String]) -> bool) -> Vec<String> {
    staff().into_iter().filter(|r| test(r)).map(|r| r[0].clone()).collect()
}

#[test]
fn where_compares_numbers_as_numbers() {
    let want = ids_where(|r| r[3].parse::<i64>().unwrap_or(0) > 60_000);
    assert_eq!(first_column("select $id where $salary > 60000"), want);
    // As text "9" > "60000", so this would be wrong if compared as strings.
    let older = ids_where(|r| r[4].parse::<i64>().unwrap_or(0) > 9);
    assert_eq!(first_column("select $id where $age > 9").len(), older.len());
}

#[test]
fn column_refs_by_number_name_and_braces_agree() {
    let a = first_column("select $1 where $5 == 33");
    assert_eq!(a, first_column("select $id where $age == 33"));
    assert_eq!(a, first_column("select ${id} where ${age} == 33"));
    assert!(!a.is_empty());
}

#[test]
fn and_or_not_and_parentheses_follow_precedence() {
    let want = ids_where(|r| {
        let (dept, age) = (r[2].as_str(), r[4].parse::<i64>().unwrap_or(0));
        (dept == "eng" || dept == "hr") && !(age < 30)
    });
    let got = first_column("select $id where ($dept == \"eng\" || $dept == \"hr\") && !($age < 30)");
    assert_eq!(got, want);
    let flat = first_column("select $id where $dept == \"eng\" || $dept == \"hr\" && $age >= 30");
    let flat_want = ids_where(|r| r[2] == "eng" || (r[2] == "hr" && r[4].parse::<i64>().unwrap_or(0) >= 30));
    assert_eq!(flat, flat_want, "&& binds tighter than ||");
}

#[test]
fn arithmetic_uses_the_usual_precedence_and_power_is_right_associative() {
    let r = rows("select 2 + 3 * 4, (2 + 3) * 4, 2 ^ 3 ^ 2, 7 % 4, 10 / 4, -$id where $id == 3");
    assert_eq!(r, vec![["14", "20", "512", "3", "2.5", "-3"]]);
    assert_eq!(
        rows("select $age-5 where $id == 10")[0][0],
        "25",
        "$age-5 is a subtraction"
    );
}

#[test]
fn regex_match_and_not_match_with_flags() {
    let want = ids_where(|r| r[1].contains("Garcia"));
    assert_eq!(first_column("select $id where $name ~ /Garcia/"), want);
    assert_eq!(first_column("select $id where $name ~ /garcia$/i"), want);
    let rest = ids_where(|r| !r[1].contains("Garcia"));
    assert_eq!(first_column("select $id where $name !~ /Garcia/"), rest);
}

#[test]
fn order_by_several_keys_and_output_column_numbers() {
    let r = rows("select $dept, $id order by 1, $age desc, 2 desc limit 200");
    assert_eq!(r.len(), ROWS);
    let depts: Vec<&str> = r.iter().map(|row| row[0].as_str()).collect();
    let mut sorted = depts.clone();
    sorted.sort();
    assert_eq!(depts, sorted, "grouped by dept first");
    for pair in r.windows(2).filter(|p| p[0][0] == p[1][0]) {
        let age = |row: &Vec<String>| staff_row(row[1].parse().unwrap_or(0))[4].parse::<i64>().unwrap_or(0);
        assert!(age(&pair[0]) >= age(&pair[1]), "age descending inside a dept: {pair:?}");
    }
}

#[test]
fn order_by_sorts_numbers_by_value_and_empty_cells_last() {
    let ids: Vec<usize> = first_column("select $id order by $id desc limit 5")
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();
    assert_eq!(ids, [119, 118, 117, 116, 115]);
    let notes = first_column("select $note order by $note");
    assert!(
        notes[..notes.len() - 18].iter().all(|n| !n.is_empty()),
        "empties are last"
    );
    let desc = first_column("select $note order by $note desc");
    assert!(
        desc[desc.len() - 18..].iter().all(String::is_empty),
        "and still last when descending"
    );
}

#[test]
fn limit_cuts_and_star_and_ranges_pick_columns() {
    assert_eq!(rows("select * limit 3").len(), 3);
    assert_eq!(rows("select * limit 1")[0], staff_row(0));
    assert_eq!(rows("select $2..4 limit 1")[0], staff_row(0)[1..4].to_vec());
    let named = select("select $id as who, $age*2 as double limit 1").map(|r| r.headers().to_vec());
    assert_eq!(named, Ok(vec!["who".to_string(), "double".to_string()]));
}

#[test]
fn headers_are_the_names_or_the_text_of_the_expression() {
    let headers = select("select $name, $age + 1, upper($dept) limit 1").map(|r| r.headers().to_vec());
    assert_eq!(
        headers,
        Ok(vec![
            "name".to_string(),
            "$age + 1".to_string(),
            "upper($dept)".to_string()
        ])
    );
}

#[test]
fn an_empty_cell_stays_empty_in_arithmetic_and_never_compares_greater() {
    assert_eq!(rows("select $note + 1 where $id == 0")[0][0], "");
    let with_note = first_column("select $id where $note > \"\"");
    assert_eq!(with_note.len(), ROWS - 18, "empty notes do not count as greater");
    assert_eq!(first_column("select $id where $note == \"\"").len(), 18);
}

#[test]
fn a_table_without_a_header_uses_numbers() {
    let table: Vec<Vec<String>> = vec![vec!["a".into(), "3".into()], vec!["b".into(), "10".into()]];
    let r = crate::query::run_query("select $1 where $2 > 5", &[], 2, &table);
    assert_eq!(r.map(|r| r.rows().to_vec()), Ok(vec![vec!["b".to_string()]]));
    let err = crate::query::run_query("select $name", &[], 2, &table);
    assert!(err.is_err());
}
