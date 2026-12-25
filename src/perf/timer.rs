//! Times a scope: records when dropped.

use std::time::Instant;

use super::PerfLog;

/// Records its lifetime under a name when it is dropped. Inert when
/// recording was off at the start.
pub struct Timer {
    live: Option<(PerfLog, &'static str, Instant)>,
}

impl Timer {
    pub(super) fn start(log: Option<PerfLog>, name: &'static str) -> Self {
        Self {
            live: log.map(|l| (l, name, Instant::now())),
        }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        if let Some((log, name, started)) = self.live.take() {
            log.record(name, started.elapsed());
        }
    }
}
