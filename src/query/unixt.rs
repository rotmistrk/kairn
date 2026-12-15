//! Reading dates and times written in many ways into unix seconds.
//!
//! The main shape is `DATE [SEP TIME] [TZ]`: see `tasks/013-csv-select-query.md`
//! for the rules. Anything else falls back to epoch numbers, RFC 2822 and
//! the common log format.

use std::sync::OnceLock;

use chrono::{DateTime, Duration, Local, LocalResult, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use regex::Regex;

const MILLIS_ABOVE: f64 = 1e11;

/// The date-and-time pattern; None only if the constant pattern were bad.
fn main_shape() -> Option<&'static Regex> {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            r"^\s*(?:(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})|(\d{4})(\d{2})(\d{2}))",
            r"(?:[ T_](\d{1,2})(?::?(\d{2}))?(?::?(\d{2}))?(?:[.,]\d+)?)?",
            r"\s*(Z|UTC|GMT|[+-]\d{1,2}(?::?\d{2})?)?\s*$",
        ))
        .ok()
    })
    .as_ref()
}

/// Unix seconds for `text`, or None when it does not read as a time.
pub fn parse_unixt(text: &str) -> Option<i64> {
    let text = text.trim();
    compact_datetime(text)
        .or_else(|| main(text))
        .or_else(|| epoch(text))
        .or_else(|| DateTime::parse_from_rfc2822(text).ok().map(|d| d.timestamp()))
        .or_else(|| {
            DateTime::parse_from_str(text, "%d/%b/%Y:%H:%M:%S %z")
                .ok()
                .map(|d| d.timestamp())
        })
}

/// `yyyymmddHHMMSS`, 14 digits.
fn compact_datetime(text: &str) -> Option<i64> {
    if text.len() != 14 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let naive = NaiveDateTime::parse_from_str(text, "%Y%m%d%H%M%S").ok()?;
    Some(local_seconds(naive))
}

fn main(text: &str) -> Option<i64> {
    let shape = main_shape()?;
    let caps = shape.captures(text)?;
    let num = |i: usize| caps.get(i).and_then(|m| m.as_str().parse::<u32>().ok());
    let (y, m, d) = match caps.get(1) {
        Some(_) => (num(1)?, num(2)?, num(3)?),
        None => (num(4)?, num(5)?, num(6)?),
    };
    let date = NaiveDate::from_ymd_opt(y as i32, m, d)?;
    let time = NaiveTime::from_hms_opt(num(7).unwrap_or(0), num(8).unwrap_or(0), num(9).unwrap_or(0))?;
    let naive = date.and_time(time);
    match caps.get(10).map(|m| m.as_str()) {
        None => Some(local_seconds(naive)),
        Some("Z" | "UTC" | "GMT") => Some(naive.and_utc().timestamp()),
        Some(offset) => Some(naive.and_utc().timestamp() - offset_seconds(offset)?),
    }
}

/// `+04:00`, `+4:00`, `+0400`, `+04`, `-03:30` in seconds east of UTC.
fn offset_seconds(text: &str) -> Option<i64> {
    let sign = if text.starts_with('-') {
        -1
    } else {
        1
    };
    let digits: String = text[1..].chars().filter(char::is_ascii_digit).collect();
    let (hours, minutes) = match (text.contains(':'), digits.len()) {
        (true, _) => {
            let (h, m) = text[1..].split_once(':')?;
            (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?)
        }
        (false, 1 | 2) => (digits.parse().ok()?, 0),
        (false, 4) => (digits[..2].parse().ok()?, digits[2..].parse().ok()?),
        _ => return None,
    };
    Some(sign * (hours * 3600 + minutes * 60))
}

/// Local time to unix seconds. An ambiguous time (clocks go back) is the
/// earlier instant; a time that does not exist (clocks go forward) is
/// moved on by the gap.
fn local_seconds(naive: NaiveDateTime) -> i64 {
    match Local.from_local_datetime(&naive) {
        LocalResult::Single(t) => t.timestamp(),
        LocalResult::Ambiguous(earlier, _) => earlier.timestamp(),
        LocalResult::None => {
            let before = Local.from_local_datetime(&(naive - Duration::days(1))).earliest();
            let offset = before.map_or(0, |t| i64::from(t.offset().local_minus_utc()));
            naive.and_utc().timestamp() - offset
        }
    }
}

/// A plain number: seconds, or milliseconds when it is huge.
fn epoch(text: &str) -> Option<i64> {
    let n: f64 = text.parse().ok().filter(|n: &f64| n.is_finite())?;
    let seconds = if n.abs() > MILLIS_ABOVE {
        n / 1000.0
    } else {
        n
    };
    Some(seconds.floor() as i64)
}
