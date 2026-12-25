//! What one scan may use: time and entries (`budget`).

use std::time::{Duration, Instant};

use super::effective::Effective;

/// Counts a scan's entries and time against the root's budget.
#[derive(Debug)]
pub struct Budget {
    start: Instant,
    time: Duration,
    entries: usize,
    spent: usize,
    stopped: bool,
}

impl Budget {
    /// A budget that starts now.
    pub fn new(limits: &Effective) -> Budget {
        let (time, entries) = limits.budget();
        Budget {
            start: Instant::now(),
            time,
            entries,
            spent: 0,
            stopped: false,
        }
    }

    /// Counts one entry; false once the time or the entries are used up.
    pub fn spend(&mut self) -> bool {
        self.spent += 1;
        self.stopped |= self.spent > self.entries || self.start.elapsed() > self.time;
        !self.stopped
    }

    /// True when the budget stopped the scan.
    pub fn stopped(&self) -> bool {
        self.stopped
    }

    /// For the log: "50000 entries in 2.0s".
    pub fn describe(&self) -> String {
        format!("{} entries in {:.1}s", self.spent, self.start.elapsed().as_secs_f64())
    }
}
