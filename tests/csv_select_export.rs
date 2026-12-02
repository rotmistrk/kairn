// Marker for mcp-lint: #[cfg(test)]
//! `:w FILE` and `:w! FILE` write a CSV table or a `:select` result to
//! another file, and the command line recalls earlier queries.

mod fixtures;
mod helpers;

use std::path::PathBuf;

use fixtures::keys::{colon, key, keys};
use fixtures::session::{open_session, read, Session};
use txv_core::event::{KeyCode, KeyMod};

const PLANS: [&str; 3] = ["free", "team", "enterprise"];

/// An export with a `#` comment header and 150 rows; some names hold commas.
fn accounts() -> String {
    let mut csv = String::from("# Accounts, July\n#id,owner,plan,seats\n");
    for i in 0..150 {
        let owner = if i % 10 == 0 {
            format!("\"Smith, Jr. {i}\"")
        } else {
            format!("owner{i}")
        };
        csv.push_str(&format!("{i},{owner},{},{}\n", PLANS[i % 3], 1 + i % 40));
    }
    csv
}

fn session() -> Session {
    open_session("accounts.csv", &accounts(), 120, 30)
}

/// Where a relative `:w` target lands: the project root.
fn target(s: &Session, name: &str) -> PathBuf {
    let docs = s.file.parent().map(PathBuf::from).unwrap_or_default();
    docs.parent().map(PathBuf::from).unwrap_or_default().join(name)
}

#[test]
fn a_result_is_written_with_its_column_names_and_the_table_file_is_left_alone() {
    let mut s = session();
    let before = s.on_disk();
    colon(
        &mut s.h,
        "select $plan, count() as n, sum($seats) as seats group by $plan order by 1",
    );
    colon(&mut s.h, "w plans.csv");
    assert!(
        s.h.screen_text().contains("Wrote the result (3 rows)"),
        "{}",
        s.h.screen_text()
    );
    let out = read(&target(&s, "plans.csv"));
    assert_eq!(out.lines().next(), Some("plan,n,seats"));
    assert_eq!(out.lines().count(), 4, "header and three groups:\n{out}");
    assert!(out.lines().any(|l| l.starts_with("enterprise,50,")), "{out}");
    assert_eq!(s.on_disk(), before, "the original file is untouched");
}

#[test]
fn an_existing_file_is_kept_unless_the_bang_form_is_used() {
    let mut s = session();
    colon(&mut s.h, "select $id limit 2");
    colon(&mut s.h, "w ids.csv");
    let first = read(&target(&s, "ids.csv"));
    colon(&mut s.h, "select $owner limit 1");
    colon(&mut s.h, "w ids.csv");
    assert!(s.h.screen_text().contains("exists; :w! "), "{}", s.h.screen_text());
    assert_eq!(read(&target(&s, "ids.csv")), first, "not replaced");
    colon(&mut s.h, "w! ids.csv");
    assert_eq!(
        read(&target(&s, "ids.csv")),
        "owner\n\"Smith, Jr. 0\"\n",
        "replaced, with the comma quoted"
    );
}

#[test]
fn the_extension_picks_the_delimiter() {
    let mut s = session();
    colon(&mut s.h, "select $id, $plan limit 3");
    colon(&mut s.h, "w result.tsv");
    assert_eq!(
        read(&target(&s, "result.tsv")),
        "id\tplan\n0\tfree\n1\tteam\n2\tenterprise\n"
    );
    colon(&mut s.h, "w result.csv");
    assert_eq!(
        read(&target(&s, "result.csv")),
        "id,plan\n0,free\n1,team\n2,enterprise\n"
    );
}

#[test]
fn the_whole_table_can_be_copied_with_its_comments_and_the_tab_stays_as_it_was() {
    let mut s = session();
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    key(&mut s.h, KeyCode::Home, KeyMod::default());
    s.h.inject_str("Z");
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    colon(&mut s.h, "w copy.csv");
    let copy = read(&target(&s, "copy.csv"));
    assert!(
        copy.starts_with("# Accounts, July\n#id,owner,plan,seats\nZ0,"),
        "edits and comments:\n{copy}"
    );
    assert_eq!(copy.lines().count(), 152);
    assert!(s.h.screen_text().contains("accounts.csv •"), "the tab is still unsaved");
    assert!(!s.on_disk().contains("Z0,"), "the original file was not written");
}

#[test]
fn a_plain_w_on_a_result_is_still_refused_and_says_how_to_export() {
    let mut s = session();
    let before = s.on_disk();
    colon(&mut s.h, "select $id limit 2");
    colon(&mut s.h, "w");
    assert!(
        s.h.screen_text().contains(":w FILE writes one"),
        "{}",
        s.h.screen_text()
    );
    assert_eq!(s.on_disk(), before);
}

#[test]
fn a_target_in_a_missing_directory_is_reported_and_nothing_is_written() {
    let mut s = session();
    colon(&mut s.h, "select $id limit 2");
    colon(&mut s.h, "w no/such/dir/out.csv");
    assert!(s.h.screen_text().contains("Could not write"), "{}", s.h.screen_text());
    assert!(!target(&s, "no").exists());
}

#[test]
fn up_and_down_in_the_command_line_recall_earlier_queries() {
    let mut s = session();
    colon(&mut s.h, "select $owner where $seats > 38");
    colon(&mut s.h, "select $id limit 1");
    key(&mut s.h, KeyCode::Char(':'), KeyMod::default());
    key(&mut s.h, KeyCode::Up, KeyMod::default());
    assert!(
        s.h.screen_text().contains(":select $id limit 1"),
        "the last query first"
    );
    key(&mut s.h, KeyCode::Up, KeyMod::default());
    assert!(
        s.h.screen_text().contains(":select $owner where $seats > 38"),
        "then the one before"
    );
    key(&mut s.h, KeyCode::Down, KeyMod::default());
    assert!(
        s.h.screen_text().contains(":select $id limit 1"),
        "Down goes forward again"
    );
    key(&mut s.h, KeyCode::Up, KeyMod::default());
    keys(&mut s.h, " || $seats == 1");
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    s.h.run_cycles(2);
    let shown = s.h.screen_text();
    assert!(
        shown.contains("Smith, Jr. 0"),
        "the edited query ran (seats 1 is row 0):\n{shown}"
    );
}
