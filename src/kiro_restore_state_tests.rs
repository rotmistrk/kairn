// Marker for mcp-lint: #[cfg(test)]
//! When a restored Kiro tab may start.

use std::time::{Duration, Instant};

use super::*;

#[test]
fn a_request_waits_for_the_session_list() {
    let mut s = KiroRestoreState::default();
    let now = Instant::now();
    s.request(&TabLabel::named("Kiro", "a"), now, now, 0);
    assert!(s.take_due(now).is_empty(), "the list is not in yet");
    assert_eq!(
        s.take_due(now + LIST_WAIT),
        [(TabLabel::named("Kiro", "a"), 0)],
        "goes ahead after waiting"
    );
    assert!(s.is_idle());
}

#[test]
fn with_the_list_in_a_request_starts_at_once() {
    let mut s = KiroRestoreState::default();
    s.set_list(KiroSessionList::with_ids(&[]));
    let now = Instant::now();
    s.request(&TabLabel::named("Kiro", "a"), now, now, 0);
    assert_eq!(s.take_due(now).len(), 1);
}

#[test]
fn a_retry_waits_for_its_time_and_the_same_title_is_asked_once() {
    let mut s = KiroRestoreState::default();
    s.set_list(KiroSessionList::with_ids(&[]));
    let now = Instant::now();
    s.request(&TabLabel::named("Kiro", "a"), now, now + Duration::from_secs(3), 2);
    s.request(&TabLabel::named("Kiro", "a"), now, now, 0);
    assert!(s.take_due(now).is_empty());
    assert_eq!(
        s.take_due(now + Duration::from_secs(3)),
        [(TabLabel::named("Kiro", "a"), 2)]
    );
}

#[test]
fn watching_replaces_an_earlier_watch_of_the_same_tab() {
    let mut s = KiroRestoreState::default();
    s.watch(&TabLabel::named("Kiro", "a"), 0);
    s.watch(&TabLabel::named("Kiro", "a"), 1);
    let watched = s.take_watched();
    assert_eq!(watched.len(), 1);
    assert_eq!(watched[0].2, 1);
    assert!(s.is_idle());
}
