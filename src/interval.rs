//! Interval — "has this much real time passed since last time?", for
//! periodic work driven by the event loop, which runs at an uneven rate.

use std::time::{Duration, Instant};

/// Due once at first, then once per `every`.
#[derive(Debug)]
pub struct Interval {
    every: Duration,
    last: Option<Instant>,
}

impl Interval {
    pub fn new(every: Duration) -> Self {
        Self { every, last: None }
    }

    /// True (and restarts the interval) when `every` has passed since the
    /// last time this returned true, or on the first call.
    pub fn due(&mut self, now: Instant) -> bool {
        let due = self
            .last
            .is_none_or(|last| now.saturating_duration_since(last) >= self.every);
        if due {
            self.last = Some(now);
        }
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_at_first_then_once_per_period() {
        let start = Instant::now();
        let mut i = Interval::new(Duration::from_secs(1));
        assert!(i.due(start));
        assert!(!i.due(start + Duration::from_millis(10)));
        assert!(!i.due(start + Duration::from_millis(999)));
        assert!(i.due(start + Duration::from_millis(1000)));
        assert!(!i.due(start + Duration::from_millis(1500)));
        assert!(i.due(start + Duration::from_millis(2600)));
    }

    #[test]
    fn many_calls_within_a_period_count_once() {
        let start = Instant::now();
        let mut i = Interval::new(Duration::from_millis(250));
        let hits = (0..1000).filter(|ms| i.due(start + Duration::from_millis(*ms))).count();
        assert_eq!(hits, 4, "0, 250, 500, 750 ms");
    }
}
