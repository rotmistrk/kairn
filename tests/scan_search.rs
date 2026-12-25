// Marker for mcp-lint: #[cfg(test)]
//! The file finder and grep leave out the root's scan `ignore` entries.

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use kairn::completer_file_finder::FileFinderCompleter;
use kairn::grep::grep_async;
use kairn::scan::limits::ScanLimits;
use kairn::scripting::ScriptEngine;
use txv_core::complete::Completer;
use txv_core::run::Waker;

fn project() -> (tempfile::TempDir, ScanLimits) {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("Library/cache")).unwrap();
    fs::write(dir.path().join("Library/cache/needle.txt"), "needle\n").unwrap();
    fs::write(dir.path().join("needle.md"), "needle\n").unwrap();
    let mut engine = ScriptEngine::new(None);
    let root = dir.path().canonicalize().unwrap();
    engine
        .eval(&format!("scan add {} -ignore Library", root.display()))
        .unwrap();
    (dir, ScanLimits::new(engine.scan().clone()))
}

fn finder_matches(finder: &FileFinderCompleter, input: &str) -> Vec<String> {
    let mut found = Vec::new();
    finder
        .complete(input, input.len(), &mut |entry| {
            found.push(entry.text().to_string());
            Ok(true)
        })
        .unwrap();
    found
}

#[test]
fn file_finder_leaves_out_ignored_entries() {
    let (dir, limits) = project();
    let finder = FileFinderCompleter::new(dir.path().to_path_buf(), limits);
    let deadline = Instant::now() + Duration::from_secs(5);
    while finder_matches(&finder, "needle").is_empty() {
        assert!(Instant::now() < deadline, "the file list never loaded");
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(finder_matches(&finder, "needle"), ["needle.md"]);
}

#[test]
fn grep_leaves_out_ignored_entries() {
    let (dir, limits) = project();
    let out = grep_async("needle", &[dir.path().to_path_buf()], &limits, Waker::noop()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !out.is_done() {
        assert!(Instant::now() < deadline, "grep did not finish");
        thread::sleep(Duration::from_millis(5));
    }
    let found: Vec<String> = out.take_entries().iter().map(|e| format!("{e:?}")).collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("needle.md"), "{found:?}");
}
