// Marker for mcp-lint: #[cfg(test)]
//! `:select` on a CSV table: the result replaces the table, read-only, and
//! `:noselect` brings the table back.

mod fixtures;
mod helpers;

use fixtures::keys::{colon, escape, key, keys};
use fixtures::session::{open_session, Session};
use helpers::tab_text;
use txv_core::event::{KeyCode, KeyMod};

const PLANS: [&str; 3] = ["free", "team", "enterprise"];
const ROWS: usize = 200;

/// An account export with a commented header and 200 rows.
fn accounts() -> String {
    let mut csv =
        String::from("# Account export, generated 2024-07-01\n#account_id,owner_email,plan,seats,signed_up\n");
    for i in 0..ROWS {
        csv.push_str(&format!(
            "acct-{i:04},owner{i}@example.com,{},{},2024-{:02}-{:02}\n",
            PLANS[i % 3],
            1 + (i * 7) % 50,
            1 + i % 12,
            1 + i % 28
        ));
    }
    csv
}

fn session() -> Session {
    open_session("accounts.csv", &accounts(), 140, 40)
}

fn seats(i: usize) -> usize {
    1 + (i * 7) % 50
}

#[test]
fn where_order_and_limit_replace_the_table() {
    let mut s = session();
    colon(
        &mut s.h,
        "select $account_id, $seats where $seats > 45 && $plan == \"team\" order by 2 desc, 1 limit 4",
    );
    let screen = s.h.screen_text();
    assert!(
        screen.contains(&tab_text(&["query", "accounts.csv"])),
        "title shows a query:\n{screen}"
    );
    assert!(screen.contains("account_id") && screen.contains("seats"), "{screen}");
    assert!(!screen.contains("owner_email"), "only the selected columns:\n{screen}");
    let want: Vec<usize> = (0..ROWS).filter(|i| i % 3 == 1 && seats(*i) > 45).collect();
    assert!(!want.is_empty());
    let first = format!(
        "acct-{:04}",
        want.iter()
            .max_by_key(|i| (seats(**i), usize::MAX - **i))
            .copied()
            .unwrap_or(0)
    );
    assert!(screen.contains(&first), "best match {first} shown:\n{screen}");
    assert!(!screen.contains("acct-0000"), "row 0 is not a team account:\n{screen}");
}

#[test]
fn aggregates_group_by_the_other_columns() {
    let mut s = session();
    colon(&mut s.h, "select $plan, count(), sum($seats) as total order by 1");
    let screen = s.h.screen_text();
    for (k, plan) in PLANS.iter().enumerate() {
        let members: Vec<usize> = (0..ROWS).filter(|i| i % 3 == k).collect();
        let total: usize = members.iter().map(|i| seats(*i)).sum();
        let row = screen
            .lines()
            .find(|l| l.contains(&format!("│{plan}")))
            .unwrap_or_else(|| panic!("row for {plan}:\n{screen}"));
        assert!(row.contains(&members.len().to_string()), "count in {row:?}");
        assert!(row.contains(&total.to_string()), "total {total} in {row:?}");
    }
    assert!(screen.contains("total"), "alias is the column name:\n{screen}");
}

#[test]
fn noselect_and_select_star_bring_the_table_back() {
    for restore in ["noselect", "select *"] {
        let mut s = session();
        colon(&mut s.h, "select $plan limit 2");
        assert!(!s.h.screen_text().contains("owner_email"));
        colon(&mut s.h, restore);
        let screen = s.h.screen_text();
        assert!(
            screen.contains("owner_email") && screen.contains("acct-0000"),
            "{restore}:\n{screen}"
        );
        assert!(
            !screen.contains(&tab_text(&["query", ""])),
            "{restore}: title is the file again\n{screen}"
        );
    }
}

#[test]
fn a_second_select_runs_on_the_whole_table_not_the_first_result() {
    let mut s = session();
    colon(&mut s.h, "select $plan limit 1");
    colon(&mut s.h, "select $owner_email where $account_id == \"acct-0150\"");
    assert!(
        s.h.screen_text().contains("owner150@example.com"),
        "{}",
        s.h.screen_text()
    );
}

#[test]
fn a_result_is_read_only_and_cannot_be_saved_over_the_file() {
    let mut s = session();
    let before = s.on_disk();
    colon(&mut s.h, "select $account_id, $plan limit 5");
    for ch in "adp".chars() {
        keys(&mut s.h, &ch.to_string());
    }
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    escape(&mut s.h);
    keys(&mut s.h, "u");
    assert!(
        s.h.screen_text().contains("read-only"),
        "tells why:\n{}",
        s.h.screen_text()
    );
    colon(&mut s.h, "w");
    assert_eq!(s.on_disk(), before, "the file is untouched");
    colon(&mut s.h, "noselect");
    assert!(s.h.screen_text().contains("owner_email"), "the table is back");
}

#[test]
fn a_bad_query_says_where_and_keeps_the_table() {
    let mut s = session();
    colon(&mut s.h, "select $account_id, $nope");
    let screen = s.h.screen_text();
    assert!(
        screen.contains("nope") && screen.contains("query col 14, command col 21"),
        "{screen}"
    );
    assert!(screen.contains("owner_email"), "the table is still shown:\n{screen}");
    colon(&mut s.h, "select $seats where");
    assert!(s.h.screen_text().contains("ends too early"), "{}", s.h.screen_text());
}

#[test]
fn sorting_keys_work_on_the_result() {
    let mut s = session();
    colon(&mut s.h, "select $account_id, $seats where $plan == \"free\" limit 30");
    keys(&mut s.h, "l");
    keys(&mut s.h, "s");
    keys(&mut s.h, "s");
    let screen = s.h.screen_text();
    let biggest = (0..ROWS).filter(|i| i % 3 == 0).take(30).map(seats).max().unwrap_or(0);
    let first_row = screen.lines().find(|l| l.contains("acct-")).unwrap_or_default();
    assert!(
        first_row.contains(&biggest.to_string()),
        "descending by seats: {first_row:?}\n{screen}"
    );
}

#[test]
fn unreadable_times_are_counted_in_the_message() {
    let mut s = session();
    colon(&mut s.h, "select unixt($owner_email) as t limit 3");
    assert!(
        s.h.screen_text().contains("200 cells are not times"),
        "{}",
        s.h.screen_text()
    );
    colon(&mut s.h, "select unixt($signed_up) as t order by 1 limit 3");
    assert!(!s.h.screen_text().contains("not times"), "dates read fine");
}

#[test]
fn edits_made_before_a_query_come_back_with_the_table() {
    let mut s = session();
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    key(&mut s.h, KeyCode::Home, KeyMod::default());
    s.h.inject_str("X");
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    colon(&mut s.h, "select $plan limit 1");
    colon(&mut s.h, "noselect");
    let saved = s.saved();
    assert!(saved.contains("Xacct-0000"), "the edit survived the query");
}
