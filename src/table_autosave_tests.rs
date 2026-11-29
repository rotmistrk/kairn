// Marker for mcp-lint: #[cfg(test)]
use std::path::Path;
use std::time::{Duration, Instant};

use super::TableAutosave;

const FILE: &str = "data/accounts.csv";

#[test]
fn a_file_is_due_once_it_has_been_unsaved_for_the_delay() {
    let mut clock = TableAutosave::default();
    let (start, delay) = (Instant::now(), Duration::from_secs(5));
    let file = Path::new(FILE);
    assert!(!clock.is_due(file, true, start, delay), "just became unsaved");
    assert!(!clock.is_due(file, true, start + Duration::from_secs(4), delay));
    assert!(clock.is_due(file, true, start + Duration::from_secs(5), delay));
}

#[test]
fn a_clean_file_starts_over() {
    let mut clock = TableAutosave::default();
    let (start, delay) = (Instant::now(), Duration::from_secs(5));
    let file = Path::new(FILE);
    clock.is_due(file, true, start, delay);
    assert!(!clock.is_due(file, false, start + Duration::from_secs(9), delay));
    assert!(
        !clock.is_due(file, true, start + Duration::from_secs(10), delay),
        "clock restarted"
    );
}

#[test]
fn files_are_timed_separately() {
    let mut clock = TableAutosave::default();
    let (start, delay) = (Instant::now(), Duration::from_secs(5));
    clock.is_due(Path::new("a.csv"), true, start, delay);
    clock.is_due(Path::new("b.csv"), true, start + Duration::from_secs(4), delay);
    let later = start + Duration::from_secs(6);
    assert!(clock.is_due(Path::new("a.csv"), true, later, delay));
    assert!(!clock.is_due(Path::new("b.csv"), true, later, delay));
}

#[test]
fn a_failure_waits_another_delay_and_is_reported_once() {
    let mut clock = TableAutosave::default();
    let (start, delay) = (Instant::now(), Duration::from_secs(5));
    let file = Path::new(FILE);
    clock.is_due(file, true, start, delay);
    let tried = start + Duration::from_secs(5);
    assert!(clock.failed(file, tried), "first failure is reported");
    assert!(!clock.is_due(file, true, tried + Duration::from_secs(4), delay));
    assert!(
        clock.is_due(file, true, tried + Duration::from_secs(5), delay),
        "retries"
    );
    assert!(
        !clock.failed(file, tried + Duration::from_secs(5)),
        "not reported again"
    );
    clock.saved(file);
    assert!(clock.failed(file, tried), "a success makes the next failure news again");
}
