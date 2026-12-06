// Marker for mcp-lint: #[cfg(test)]
//! What the hook watcher reports from tick to tick.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::HookWatch;

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

#[test]
fn startup_is_reported_once() {
    let mut w = HookWatch::default();
    let now = Instant::now();
    assert!(w.start(now));
    assert!(!w.start(now));
}

#[test]
fn opened_and_closed_files_are_the_difference_from_last_tick() {
    let mut w = HookWatch::default();
    assert_eq!(w.files(paths(&["a.rs"])), (paths(&["a.rs"]), vec![]));
    assert_eq!(w.files(paths(&["a.rs", "b.rs"])), (paths(&["b.rs"]), vec![]));
    assert_eq!(w.files(paths(&["b.rs"])), (vec![], paths(&["a.rs"])));
    assert_eq!(w.files(paths(&["b.rs"])), (vec![], vec![]));
}

#[test]
fn a_tab_switch_is_a_change_of_the_active_tab_after_the_first_tick() {
    let mut w = HookWatch::default();
    assert_eq!(w.active(Some("a.rs".into())), None, "the first tick only records");
    assert_eq!(w.active(Some("a.rs".into())), None);
    assert_eq!(w.active(Some("Shell".into())), Some("Shell".into()));
}

#[test]
fn an_idle_hook_runs_once_per_idle_period() {
    let mut w = HookWatch::default();
    let t0 = Instant::now();
    w.start(t0);
    let hooks = [(0, 500), (1, 2000)];
    let ms = w.idle_ms(None, t0 + Duration::from_millis(600));
    assert_eq!(w.idle_due(&hooks, ms), vec![0]);
    let ms = w.idle_ms(None, t0 + Duration::from_millis(2500));
    assert_eq!(w.idle_due(&hooks, ms), vec![1], "0 already ran in this period");
    let key = t0 + Duration::from_millis(3000);
    let ms = w.idle_ms(Some(key), key + Duration::from_millis(700));
    assert_eq!(w.idle_due(&hooks, ms), vec![0], "a key starts a new period");
}
