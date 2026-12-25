// Marker for mcp-lint: #[cfg(test)]
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Instant;

use super::*;

fn one(path: &str) -> Colors {
    let mut c = Colors::new();
    c.insert(PathBuf::from(path), Color::Reset);
    c
}

/// A scan that waits for `go` before it finishes.
fn held(go: Receiver<()>, result: Colors) -> impl FnOnce() -> Colors + Send + 'static {
    move || {
        let _ = go.recv();
        result
    }
}

fn wait_until_done(job: &ColorJob) {
    let start = Instant::now();
    while job.is_running() {
        assert!(start.elapsed() < Duration::from_secs(10), "the scan never finished");
        thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn a_request_while_a_scan_runs_starts_nothing_and_is_kept_once() {
    let mut job = ColorJob::new();
    let (go, rx): (Sender<()>, Receiver<()>) = channel();
    job.request_with(held(rx, one("/a")));
    assert!(job.is_running());
    for _ in 0..50 {
        job.request_with(|| panic!("a second scan must not start"));
    }
    assert!(!job.rerun_due(), "not while the scan runs");
    go.send(()).unwrap_or_else(|e| panic!("{e}"));
    wait_until_done(&job);
    assert_eq!(job.take(), Some(one("/a")));
    assert!(job.rerun_due(), "the kept requests are served once");
    assert!(!job.rerun_due(), "and only once");
}

#[test]
fn without_a_kept_request_nothing_is_due() {
    let mut job = ColorJob::new();
    job.request_with(|| one("/a"));
    wait_until_done(&job);
    assert!(!job.rerun_due());
    assert!(job.take().is_some());
    assert!(job.take().is_none(), "taken once");
}

#[test]
fn a_panicking_scan_does_not_wedge_the_job() {
    let mut job = ColorJob::new();
    job.request_with(|| panic!("boom"));
    wait_until_done(&job);
    assert!(job.take().is_none());
    job.request_with(|| one("/b"));
    wait_until_done(&job);
    assert_eq!(job.take(), Some(one("/b")));
}

#[test]
fn a_poll_inside_the_minimum_interval_does_nothing() {
    fn plain(_: FileStatus) -> Color {
        Color::Reset
    }
    let mut job = ColorJob::new();
    job.request_polled(Vec::new(), ScanLimits::default(), plain, Duration::from_secs(60));
    wait_until_done(&job);
    assert!(job.take().is_some(), "the first poll scans");
    job.request_polled(Vec::new(), ScanLimits::default(), plain, Duration::from_secs(60));
    assert!(!job.is_running(), "the second is too soon");
    assert!(!job.rerun_due());
    job.request_polled(Vec::new(), ScanLimits::default(), plain, Duration::ZERO);
    wait_until_done(&job);
    assert!(job.take().is_some(), "with no minimum it scans again");
}

#[test]
fn a_poll_is_due_before_any_scan_and_after_the_interval() {
    let mut job = ColorJob::new();
    assert!(job.poll_due(Duration::from_secs(60)));
    job.request_with(|| one("/a"));
    wait_until_done(&job);
    assert!(!job.poll_due(Duration::from_secs(60)));
    assert!(job.poll_due(Duration::ZERO));
}
