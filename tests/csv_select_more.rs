// Marker for mcp-lint: #[cfg(test)]
//! More `:select` scenarios on real-sized tables: grouping, ranges,
//! generated columns, substitution, headerless tables, dates, quoting, empty
//! results, a big result, and where errors end up.

mod fixtures;
mod helpers;

use fixtures::keys::{colon, keys};
use fixtures::session::{open_session, Session};

const DEPTS: [&str; 4] = ["eng", "ops", "sales", "hr"];

/// A staff export of `rows` people with a header row.
fn staff(rows: usize) -> String {
    let mut csv = String::from("id,name,dept,level,salary,joined\n");
    for i in 0..rows {
        csv.push_str(&format!(
            "{i},person{i} smith,{},{},{},2023-{:02}-{:02}\n",
            DEPTS[i % 4],
            1 + i % 3,
            50_000 + (i * 137 % 40) * 1000,
            1 + i % 12,
            1 + i % 28
        ));
    }
    csv
}

fn session(name: &str, csv: &str) -> Session {
    open_session(name, csv, 150, 40)
}

fn screen(s: &Session) -> String {
    s.h.screen_text()
}

#[test]
fn an_explicit_group_by_and_a_two_key_implicit_group() {
    let mut s = session("staff.csv", &staff(120));
    colon(&mut s.h, "select $dept, count() group by $dept order by 1");
    let shown = screen(&s);
    for dept in DEPTS {
        let row = shown
            .lines()
            .find(|l| l.contains(&format!("│{dept}")))
            .unwrap_or_default();
        assert!(row.contains("30"), "{dept} has 30 people: {row:?}\n{shown}");
    }
    colon(&mut s.h, "select $dept, $level, count(), sum($salary) order by 1, 2");
    let shown = screen(&s);
    let rows = shown
        .lines()
        .filter(|l| DEPTS.iter().any(|d| l.contains(&format!("│{d}"))))
        .count();
    assert_eq!(rows, 12, "four departments by three levels:\n{shown}");
}

#[test]
fn column_ranges_in_the_list_and_in_order_by() {
    let mut s = session("staff.csv", &staff(60));
    colon(&mut s.h, "select $2..4 order by $dept, $level desc limit 3");
    let shown = screen(&s);
    for header in ["name", "dept", "level"] {
        assert!(shown.contains(header), "{header} column:\n{shown}");
    }
    assert!(!shown.contains("salary"), "the range stops at $4:\n{shown}");
    colon(&mut s.h, "select $id order by $3..4");
    assert!(screen(&s).contains("id"), "a range works as an order by key");
}

#[test]
fn first_last_and_any_make_numbered_columns_and_clashes_ask_for_an_alias() {
    let mut s = session("staff.csv", &staff(120));
    colon(
        &mut s.h,
        "select $dept, first(3, $id), last(2, $id) as tail group by $dept order by 1",
    );
    let shown = screen(&s);
    for header in ["first.1", "first.2", "first.3", "tail.1", "tail.2"] {
        assert!(shown.contains(header), "{header}:\n{shown}");
    }
    let eng = shown.lines().find(|l| l.contains("│eng")).unwrap_or_default();
    let cells: Vec<&str> = eng.split('│').map(str::trim).collect();
    let want = ["eng", "0", "4", "8", "116", "112"];
    assert_eq!(
        cells[1..7],
        want,
        "first ids 0, 4, 8, then the last two, 116 and 112: {eng:?}"
    );
    colon(&mut s.h, "select first(2, $id), first(2, $level)");
    assert!(screen(&s).contains("Two columns are named first.1"), "{}", screen(&s));
}

#[test]
fn substitution_with_other_delimiters_dollars_and_the_sub_function() {
    let mut s = session("staff.csv", &staff(30));
    colon(
        &mut s.h,
        r"select $name ~ s/(\w+) (\w+)/\2, \1/ as swapped where $id < 3",
    );
    assert!(screen(&s).contains("smith, person0"), "{}", screen(&s));
    colon(&mut s.h, "select $joined ~ s|-|/|g as slashed where $id == 1");
    assert!(screen(&s).contains("2023/02/02"), "{}", screen(&s));
    colon(&mut s.h, r#"select $name ~ s#person#cost $# as shown where $id == 2"#);
    assert!(screen(&s).contains("cost $2 smith"), "{}", screen(&s));
    colon(
        &mut s.h,
        r#"select sub($name, /smith/, "SMITH", "g") as loud where $id == 4"#,
    );
    assert!(screen(&s).contains("person4 SMITH"), "{}", screen(&s));
}

#[test]
fn a_table_without_a_header_uses_numbers_and_names_give_a_message() {
    let mut csv = String::new();
    for i in 0..80 {
        csv.push_str(&format!("{i},{},{}\n", DEPTS[i % 4], 100 + i));
    }
    let mut s = session("raw.csv", &csv);
    colon(&mut s.h, "select $2, sum($3) group by $2 order by 1");
    let shown = screen(&s);
    assert!(shown.contains("$2") && shown.contains("eng"), "{shown}");
    colon(&mut s.h, "select $dept");
    assert!(screen(&s).contains("no header row"), "{}", screen(&s));
}

#[test]
fn dates_convert_to_seconds_and_format_back() {
    let mut s = session("staff.csv", &staff(60));
    colon(
        &mut s.h,
        r#"select $joined, strftime("%Y/%m/%d", unixt($joined)) as again where $id == 13"#,
    );
    let row = screen(&s)
        .lines()
        .find(|l| l.contains("2023-02-14"))
        .unwrap_or_default()
        .to_string();
    assert!(row.contains("2023/02/14"), "round trip: {row:?}");
    colon(&mut s.h, "select unixt($joined) as t order by 1 limit 2");
    assert!(!screen(&s).contains("not times"), "every date reads");
}

#[test]
fn limit_zero_an_empty_result_and_a_one_row_table() {
    let mut s = session("staff.csv", &staff(60));
    colon(&mut s.h, "select * limit 0");
    assert!(screen(&s).contains("0 rows, 6 columns"), "{}", screen(&s));
    assert!(screen(&s).contains("salary"), "the header is still shown");
    colon(&mut s.h, "select $id where $id > 9999");
    assert!(screen(&s).contains("0 rows, 1 columns"), "{}", screen(&s));
    colon(&mut s.h, "noselect");
    assert!(screen(&s).contains("person0 smith"), "the table is back");
    let mut one = session("one.csv", "id,name\n7,solo\n");
    colon(&mut one.h, "select $name, count()");
    assert!(
        screen(&one).contains("solo") && screen(&one).contains("1 rows"),
        "{}",
        screen(&one)
    );
}

#[test]
fn quotes_commas_and_newlines_in_cells_survive_the_query() {
    let csv = "id,quote,note\n1,\"Smith, Jane\",\"said \"\"hi\"\"\"\n2,plain,\"two\nlines\"\n3,\"a,b,c\",x\n";
    let mut s = session("quotes.csv", csv);
    colon(&mut s.h, "select $quote, $note where $id != 2 order by 1");
    let shown = screen(&s);
    assert!(shown.contains("Smith, Jane") && shown.contains("a,b,c"), "{shown}");
    assert!(shown.contains("said \"hi\""), "doubled quotes read as one:\n{shown}");
    colon(&mut s.h, "select $note ~ s/\"/'/g as q where $id == 1");
    assert!(screen(&s).contains("said 'hi'"), "{}", screen(&s));
}

#[test]
fn a_result_of_twelve_thousand_rows_scrolls_and_sorts() {
    let mut s = session("big.csv", &staff(12_000));
    colon(&mut s.h, "select $id, $salary, $name order by 2 desc, 1");
    assert!(screen(&s).contains("12000 rows, 3 columns"), "{}", screen(&s));
    keys(&mut s.h, "G");
    let shown = screen(&s);
    assert!(shown.contains("50000"), "the lowest salary is at the end:\n{shown}");
    keys(&mut s.h, "g");
    assert!(
        screen(&s).contains("89000"),
        "and the highest at the top:\n{}",
        screen(&s)
    );
}

#[test]
fn errors_reach_the_message_ring_with_their_column() {
    let mut s = session("staff.csv", &staff(30));
    colon(&mut s.h, "select $id, $nope where $id > 3");
    let ring: Vec<String> =
        s.h.state
            .messages()
            .lock()
            .map(|r| r.entries().iter().map(|m| m.text().to_string()).collect())
            .unwrap_or_default();
    let found = ring
        .iter()
        .any(|t| t.contains("No column named 'nope'") && t.contains("(query col 6, command col 13)"));
    assert!(found, "ring: {ring:#?}");
}
