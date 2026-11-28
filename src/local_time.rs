//! LocalTime — a Unix timestamp as a calendar date and clock time in the
//! user's time zone (the C library's `localtime_r`, which follows `TZ`).

use std::mem;

/// Calendar fields of one moment in local time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    /// Seconds east of UTC at that moment (daylight saving included).
    utc_offset: i64,
}

impl LocalTime {
    /// `epoch_secs` (seconds since 1970-01-01 UTC) in local time.
    pub fn at(epoch_secs: i64) -> Self {
        let t = epoch_secs as libc::time_t;
        // SAFETY: `tm` is plain data; localtime_r only writes into it.
        let mut tm: libc::tm = unsafe { mem::zeroed() };
        let ok = unsafe { !libc::localtime_r(&t, &mut tm).is_null() };
        if !ok {
            log::warn!("localtime_r failed for {epoch_secs}; showing UTC");
            return Self::utc(epoch_secs);
        }
        Self {
            year: i64::from(tm.tm_year) + 1900,
            month: (tm.tm_mon + 1) as u32,
            day: tm.tm_mday as u32,
            hour: tm.tm_hour as u32,
            minute: tm.tm_min as u32,
            second: tm.tm_sec as u32,
            utc_offset: tm.tm_gmtoff,
        }
    }

    /// `epoch_secs` in UTC, without the C library.
    pub fn utc(epoch_secs: i64) -> Self {
        let (year, month, day) = civil_from_days(epoch_secs.div_euclid(86_400));
        let secs = epoch_secs.rem_euclid(86_400) as u32;
        Self {
            year,
            month,
            day,
            hour: secs / 3600,
            minute: secs % 3600 / 60,
            second: secs % 60,
            utc_offset: 0,
        }
    }

    /// `YYYY/MM/DD`.
    pub fn date(&self) -> String {
        format!("{:04}/{:02}/{:02}", self.year, self.month, self.day)
    }

    /// `HH:MM:SS`.
    pub fn time(&self) -> String {
        format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }

    pub fn hms(&self) -> (u32, u32, u32) {
        (self.hour, self.minute, self.second)
    }

    pub fn utc_offset(&self) -> i64 {
        self.utc_offset
    }
}

/// (year, month, day) of a day count since 1970-01-01 (Howard Hinnant's
/// civil-from-days algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 {
        mp + 3
    } else {
        mp - 9
    };
    let year = i64::from(yoe) + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
#[path = "local_time_tests.rs"]
mod tests;
