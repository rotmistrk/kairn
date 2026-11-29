// Marker for mcp-lint: #[cfg(test)]
use super::fixture::{rows, select, staff, ROWS};

fn dept_rows(dept: &str) -> Vec<Vec<String>> {
    staff().into_iter().filter(|r| r[2] == dept).collect()
}

fn num(r: &[String], col: usize) -> f64 {
    r[col].parse().unwrap_or(0.0)
}

#[test]
fn aggregates_group_by_the_other_select_items() {
    let r = rows("select $dept, count(), sum($salary), avg($age) order by 1");
    assert_eq!(r.len(), 4);
    for row in &r {
        let members = dept_rows(&row[0]);
        assert_eq!(row[1], members.len().to_string(), "count for {}", row[0]);
        let total: f64 = members.iter().map(|m| num(m, 3)).sum();
        assert_eq!(row[2], format!("{total}"), "sum for {}", row[0]);
        let mean = members.iter().map(|m| num(m, 4)).sum::<f64>() / members.len() as f64;
        assert!((num(row, 3) - mean).abs() < 1e-9, "avg for {}: {row:?}", row[0]);
    }
}

#[test]
fn only_aggregates_make_a_single_row_even_for_no_input() {
    assert_eq!(
        rows("select count(), min($age), max($age)")[0],
        [ROWS.to_string(), "20".into(), "59".into()]
    );
    assert_eq!(rows("select count(), sum($age) where $age > 1000")[0], ["0", "0"]);
}

#[test]
fn explicit_group_by_overrides_the_implicit_key() {
    let r = rows("select count() group by $dept order by 1 desc");
    assert_eq!(r, vec![["30"]; 4]);
    let by_age_band = rows("select count() group by $age - $age % 10 order by 1 desc limit 1");
    assert_eq!(by_age_band.len(), 1);
}

#[test]
fn count_with_an_argument_skips_empty_cells() {
    assert_eq!(rows("select count($note)")[0][0], (ROWS - 18).to_string());
    assert_eq!(rows("select count()")[0][0], ROWS.to_string());
}

#[test]
fn median_and_percentiles_interpolate() {
    let ages: Vec<f64> = (0..ROWS).map(|i| num(&staff()[i], 4)).collect();
    let mut sorted = ages.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let median = (sorted[59] + sorted[60]) / 2.0;
    assert_eq!(rows("select median($age)")[0][0], format!("{median}"));
    assert_eq!(rows("select p(0, $age), p(100, $age)")[0], ["20", "59"]);
    assert_eq!(rows("select p(50, $age)")[0][0], rows("select median($age)")[0][0]);
}

#[test]
fn min_and_max_work_on_text_too() {
    assert_eq!(
        rows("select min($name), max($name)")[0],
        ["Alice Brandt-Lee", "Fatima Smith"]
    );
}

#[test]
fn first_last_and_any_give_one_column_or_n() {
    let r = rows("select $dept, first($id), last($id) order by 1");
    for row in &r {
        let members = dept_rows(&row[0]);
        assert_eq!(row[1], members[0][0]);
        assert_eq!(row[2], members[members.len() - 1][0]);
    }
    let three = select("select $dept, first(3, $id) order by 1").map(|r| r.headers().to_vec());
    assert_eq!(
        three,
        Ok(["dept", "first.1", "first.2", "first.3"].map(String::from).to_vec())
    );
    let renamed = select("select $dept, last(2, $id) as tail").map(|r| r.headers().to_vec());
    assert_eq!(renamed, Ok(["dept", "tail.1", "tail.2"].map(String::from).to_vec()));
}

#[test]
fn first_follows_the_row_level_order_by_keys() {
    let r = rows("select $dept, first(2, $id) group by $dept order by $age desc, $dept");
    for row in &r {
        let mut members = dept_rows(&row[0]);
        members.sort_by(|a, b| num(b, 4).total_cmp(&num(a, 4)));
        assert_eq!(&row[1], &members[0][0], "oldest of {}", row[0]);
        assert_eq!(&row[2], &members[1][0]);
    }
}

#[test]
fn a_group_shorter_than_n_leaves_the_rest_empty() {
    let r = rows("select first(40, $id) where $id < 3");
    assert_eq!(r[0][..3], ["0", "1", "2"]);
    assert!(r[0][3..].iter().all(String::is_empty));
}

#[test]
fn order_by_can_use_an_aggregate_and_limit_applies_after() {
    let r = rows("select $dept, sum($salary) order by sum($salary) desc limit 2");
    assert_eq!(r.len(), 2);
    assert!(num(&r[0], 1) >= num(&r[1], 1));
}

#[test]
fn aggregates_in_where_are_refused_with_a_message() {
    let err = select("select $id where sum($age) > 3").expect_err("aggregate in where");
    assert!(err.message().contains("where"), "{err}");
}
