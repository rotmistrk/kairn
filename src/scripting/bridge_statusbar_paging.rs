//! `statusbar paging` — how an opened menu shows what does not fit.
//!
//! `-key KEY`: the key that shows the next page while a sequence is half
//! typed (unless KEY continues the sequence). `-every DURATION` (`2s`,
//! `500ms`): turn the page by itself (the default is `-every 2s`). `off`:
//! neither. Each call replaces both settings.

use std::time::Duration;

use rusticle::error::TclError;
use rusticle::value::TclValue;
use txv_core::keymap::parse_key;

use super::bridge_keymap_opts::{option, split_options};
use super::bridge_statusbar::change;
use crate::keymap::SharedBindings;

/// `statusbar paging ?-key KEY? ?-every DURATION?` or `statusbar paging off`.
pub fn paging(bindings: &SharedBindings, args: &[String]) -> Result<TclValue, TclError> {
    if let [off] = args {
        if off == "off" {
            return change(bindings, |l| l.set_paging(None, None));
        }
    }
    let (_, options) = split_options("statusbar paging", args, 0, &["-key", "-every"])?;
    if options.is_empty() {
        return Err(TclError::new(
            "statusbar paging: usage: statusbar paging ?-key KEY? ?-every DURATION? | off",
        ));
    }
    let key = match option(&options, "-key") {
        Some(k) => Some(parse_key(k).map_err(|e| TclError::new(format!("statusbar paging -key: {e}")))?),
        None => None,
    };
    let every = match option(&options, "-every") {
        Some(d) => Some(parse_duration(d)?),
        None => None,
    };
    change(bindings, |l| l.set_paging(key, every))
}

/// "2s", "1.5s" or "500ms".
fn parse_duration(text: &str) -> Result<Duration, TclError> {
    let bad = || TclError::new(format!("statusbar paging -every: want 2s or 500ms, got '{text}'"));
    let (number, scale) = match text.strip_suffix("ms") {
        Some(n) => (n, 0.001),
        None => (text.strip_suffix('s').ok_or_else(bad)?, 1.0),
    };
    let value: f64 = number.parse().map_err(|_| bad())?;
    if !value.is_finite() || value < 0.0 {
        return Err(bad());
    }
    Ok(Duration::from_secs_f64(value * scale))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::parse_duration;

    #[test]
    fn seconds_and_milliseconds() {
        assert_eq!(parse_duration("2s").ok(), Some(Duration::from_secs(2)));
        assert_eq!(parse_duration("500ms").ok(), Some(Duration::from_millis(500)));
    }

    #[test]
    fn a_unit_is_required() {
        assert!(parse_duration("2").is_err());
        assert!(parse_duration("-1s").is_err());
    }
}
