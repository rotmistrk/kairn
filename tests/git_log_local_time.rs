// Marker for mcp-lint: #[cfg(test)]
//! The Log tab shows commit dates in local time, not UTC.
//!
//! This file holds a single test because it sets the process time zone
//! (`TZ`); no other test in this binary may run alongside it.

mod helpers;

use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use git2::{Repository, Signature, Time};
use helpers::{temp_project, TestHarness};
use kairn::commands::CM_GIT_LOG;

extern "C" {
    /// Re-read `TZ` (POSIX).
    fn tzset();
}

/// India Standard Time: UTC+05:30 all year, no daylight saving.
const ZONE: &str = "Asia/Kolkata";

/// (UTC epoch, message): both fall on the next day in India.
const COMMITS: [(i64, &str); 2] = [
    // 2024-03-10 20:00 UTC = 2024-03-11 01:30 IST.
    (1_710_100_800, "Page results lists with PgUp and PgDn"),
    // 2024-06-30 18:45 UTC = 2024-07-01 00:15 IST.
    (1_719_773_100, "Label multi-root locations as rootName:path"),
];

fn commit_at(repo: &Repository, file: &Path, (epoch, message): (i64, &str)) {
    let root = repo.workdir().unwrap_or_else(|| panic!("no workdir"));
    std::fs::write(root.join(file), format!("{message}\n")).unwrap_or_else(|e| panic!("write: {e}"));
    let mut index = repo.index().unwrap_or_else(|e| panic!("index: {e}"));
    index.add_path(file).unwrap_or_else(|e| panic!("add: {e}"));
    index.write().unwrap_or_else(|e| panic!("index write: {e}"));
    let tree_id = index.write_tree().unwrap_or_else(|e| panic!("tree: {e}"));
    let tree = repo.find_tree(tree_id).unwrap_or_else(|e| panic!("find tree: {e}"));
    let sig = Signature::new("Dana Reviewer", "dana@example.com", &Time::new(epoch, 0))
        .unwrap_or_else(|e| panic!("signature: {e}"));
    let parent = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
        .unwrap_or_else(|e| panic!("commit: {e}"));
}

#[test]
fn log_dates_are_shown_in_the_local_time_zone() {
    std::env::set_var("TZ", ZONE);
    // SAFETY: tzset only re-reads TZ; this is the only test in the binary.
    unsafe { tzset() };

    let dir = temp_project(&[("CHANGES.md", "# Changes\n")]);
    let repo = Repository::init(dir.path()).unwrap_or_else(|e| panic!("init: {e}"));
    for commit in COMMITS {
        commit_at(&repo, Path::new("CHANGES.md"), commit);
    }

    let mut h = TestHarness::with_size(dir.path(), 120, 30);
    h.run_cycles(2);
    h.dispatch_command(CM_GIT_LOG, None);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !h.contains("rootName:path") {
        assert!(Instant::now() < deadline, "log did not load:\n{}", h.screen_text());
        sleep(Duration::from_millis(20));
        h.run_cycles(2);
    }

    let screen = h.screen_text();
    assert!(screen.contains("2024/03/11"), "IST date of the first commit:\n{screen}");
    assert!(
        screen.contains("2024/07/01"),
        "IST date of the second commit:\n{screen}"
    );
    assert!(!screen.contains("2024/03/10"), "UTC date must not show:\n{screen}");
    assert!(!screen.contains("2024/06/30"), "UTC date must not show:\n{screen}");
}
