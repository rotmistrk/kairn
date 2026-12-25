// Marker for mcp-lint: #[cfg(test)]
use super::*;

const MS: Duration = Duration::from_millis(1);

#[test]
fn nothing_is_recorded_while_off() {
    let log = PerfLog::new();
    log.record("a", MS);
    log.time("b", || ());
    drop(log.timer("c"));
    assert!(log.snapshot().is_empty());
}

#[test]
fn calls_add_up_by_name_biggest_total_first() {
    let log = PerfLog::new();
    log.enable(None);
    log.record("small", MS);
    log.record("big", MS * 5);
    log.record("big", MS * 7);
    let all = log.snapshot();
    assert_eq!(all[0].0, "big");
    assert_eq!(
        (all[0].1.count(), all[0].1.total(), all[0].1.max()),
        (2, MS * 12, MS * 7)
    );
    assert_eq!(all[1].0, "small");
}

#[test]
fn a_timer_records_its_lifetime_and_time_returns_the_value() {
    let log = PerfLog::new();
    log.enable(None);
    let value = log.time("work", || {
        std::thread::sleep(Duration::from_millis(5));
        42
    });
    assert_eq!(value, 42);
    let stat = log.snapshot()[0].1;
    assert!(stat.total() >= Duration::from_millis(5), "{stat:?}");
    assert_eq!(stat.count(), 1);
}

#[test]
fn a_timer_started_while_off_stays_inert_after_it_is_switched_on() {
    let log = PerfLog::new();
    let t = log.timer("early");
    log.enable(None);
    drop(t);
    assert!(log.snapshot().is_empty());
}

#[test]
fn reset_clears_and_off_stops_recording() {
    let log = PerfLog::new();
    log.enable(Some(MS * 10));
    assert_eq!(log.slow(), MS * 10);
    log.record("a", MS);
    log.reset();
    assert!(log.snapshot().is_empty());
    log.disable();
    log.record("a", MS);
    assert!(log.snapshot().is_empty());
}

#[test]
fn clones_share_one_record_across_threads() {
    let log = PerfLog::new();
    log.enable(None);
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let l = log.clone();
            std::thread::spawn(move || l.record("shared", MS))
        })
        .collect();
    for h in handles {
        h.join().unwrap_or_else(|_| panic!("thread panicked"));
    }
    assert_eq!(log.snapshot()[0].1.count(), 4);
}

#[test]
fn the_report_names_the_state_and_the_biggest_users() {
    let log = PerfLog::new();
    let off = report_lines(&log);
    assert!(off[0].starts_with("perf off"), "{off:?}");
    log.enable(None);
    log.record("tree tick", MS * 3);
    let on = report_lines(&log);
    assert!(on[0].starts_with("perf on"), "{on:?}");
    assert!(on[1].contains("tree tick") && on[1].contains("3.0 ms"), "{on:?}");
}
