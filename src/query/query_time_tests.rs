// Marker for mcp-lint: #[cfg(test)]
use chrono::{Local, TimeZone};

use super::fixture::{rows, select};

fn unixt(cell: &str) -> String {
    let table = vec![vec![cell.to_string()]];
    let headers = vec!["t".to_string()];
    match crate::query::run_query("select unixt($t)", &headers, 1, &table) {
        Ok(r) => r.rows()[0][0].clone(),
        Err(e) => panic!("{cell}: {e}"),
    }
}

fn local(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> String {
    let t = Local.with_ymd_and_hms(y, mo, d, h, mi, s).earliest();
    t.map_or_else(String::new, |t| t.timestamp().to_string())
}

#[test]
fn explicit_zones_are_the_same_instant() {
    let utc = "1717669800";
    for cell in [
        "2024-06-06 10:30:00Z",
        "2024-06-06T10:30:00 UTC",
        "2024/06/06 10:30 GMT",
        "2024.06.06_10:30:00 +00:00",
        "2024-06-06 14:30:00 +04:00",
        "2024-06-06 14:30 +0400",
        "2024-06-06 14:30 +04",
        "2024-06-06 14:30 +4:00",
        "2024-06-06 07:00 -03:30",
        "20240606 1030 Z",
        "20240606T103000Z",
    ] {
        assert_eq!(unixt(cell), utc, "{cell}");
    }
}

#[test]
fn no_zone_means_local_time_and_a_missing_time_means_midnight() {
    assert_eq!(unixt("2024-06-06 10:30:00"), local(2024, 6, 6, 10, 30, 0));
    assert_eq!(unixt("2024-6-6"), local(2024, 6, 6, 0, 0, 0));
    assert_eq!(unixt("20240606"), local(2024, 6, 6, 0, 0, 0));
    assert_eq!(unixt("  2024-06-06 10  "), local(2024, 6, 6, 10, 0, 0));
    assert_eq!(unixt("2024-06-06 10:30:15.750"), local(2024, 6, 6, 10, 30, 15));
    assert_eq!(unixt("2024-06-06 10:30:15,5"), local(2024, 6, 6, 10, 30, 15));
    assert_eq!(unixt("20240606103015"), local(2024, 6, 6, 10, 30, 15));
}

#[test]
fn numbers_are_epoch_seconds_or_milliseconds() {
    assert_eq!(unixt("1717669800"), "1717669800");
    assert_eq!(unixt("1717669800123"), "1717669800");
    assert_eq!(unixt("12345678"), "12345678", "not a valid yyyymmdd, so an epoch");
}

#[test]
fn rfc_2822_and_log_format() {
    assert_eq!(unixt("Thu, 06 Jun 2024 10:30:00 +0000"), "1717669800");
    assert_eq!(unixt("06/Jun/2024:10:30:00 +0000"), "1717669800");
    assert_eq!(unixt("10/Oct/2000:13:55:36 -0700"), "971211336");
}

#[test]
fn what_is_not_a_time_is_empty_and_counted() {
    assert_eq!(unixt("2024-06-06 10:30 PST"), "");
    assert_eq!(unixt("yesterday"), "");
    assert_eq!(unixt("2024-13-45"), "");
    let table: Vec<Vec<String>> = ["2024-06-06", "nope", "also nope", ""]
        .iter()
        .map(|c| vec![c.to_string()])
        .collect();
    let r = crate::query::run_query("select unixt($1)", &[], 1, &table).expect("runs");
    assert_eq!(r.bad_times(), 2, "empty cells are not errors");
}

#[test]
fn strftime_formats_unix_seconds_in_local_time() {
    let want = Local
        .timestamp_opt(1717669800, 0)
        .single()
        .map(|t| t.format("%Y-%m-%d %H:%M").to_string());
    let got = rows(r#"select strftime("%Y-%m-%d %H:%M", 1717669800) where $id == 0"#)[0][0].clone();
    assert_eq!(Some(got), want);
}

#[test]
fn strftime_with_a_bad_format_is_empty_and_counted() {
    let r = select(r#"select strftime("%Q%", $id) where $id < 3"#).expect("runs");
    assert!(r.rows().iter().all(|row| row[0].is_empty()));
    assert_eq!(r.bad_times(), 3);
}

#[test]
fn the_staff_join_dates_convert_and_sort() {
    let r = rows("select $id, unixt($joined) order by 2 desc limit 3");
    let ts: Vec<i64> = r.iter().map(|row| row[1].parse().unwrap_or(0)).collect();
    assert!(ts[0] >= ts[1] && ts[1] >= ts[2], "{ts:?}");
}
