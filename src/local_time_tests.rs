// Marker for mcp-lint: #[cfg(test)]
use super::*;

#[test]
fn utc_calendar_matches_known_dates() {
    assert_eq!(LocalTime::utc(0).date(), "1970/01/01");
    assert_eq!(LocalTime::utc(0).time(), "00:00:00");
    // 2023-11-14 22:13:20 UTC.
    let t = LocalTime::utc(1_700_000_000);
    assert_eq!((t.date(), t.time()), ("2023/11/14".to_string(), "22:13:20".to_string()));
    // Leap day, and the second before the epoch.
    assert_eq!(LocalTime::utc(1_709_164_800).date(), "2024/02/29");
    assert_eq!(LocalTime::utc(-1).date(), "1969/12/31");
    assert_eq!(LocalTime::utc(-1).time(), "23:59:59");
}

/// Whatever the machine's time zone, local time is UTC shifted by the
/// offset localtime reports for that moment (DST changes included).
#[test]
fn local_time_is_utc_shifted_by_the_zone_offset() {
    // Commit times across several years, both DST halves, and midnights.
    let moments = [
        1_700_000_000,
        1_709_164_800,
        1_719_792_000,
        1_735_689_599,
        1_741_500_000,
        1_762_000_000,
    ];
    for epoch in moments {
        let local = LocalTime::at(epoch);
        let shifted = LocalTime::utc(epoch + local.utc_offset());
        assert_eq!(local.date(), shifted.date(), "date at {epoch}");
        assert_eq!(local.time(), shifted.time(), "time at {epoch}");
        assert!(local.utc_offset().abs() <= 14 * 3600, "offset {}", local.utc_offset());
    }
}
