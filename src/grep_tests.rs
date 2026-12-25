// Marker for mcp-lint: #[cfg(test)]
use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use tempfile::TempDir;

use super::*;
use crate::task_progress::TaskState;
use crate::views::results::ResultEntry;

fn start(input: &str, root: &Path) -> Arc<TaskOutput> {
    grep_async(input, &[root.to_path_buf()], &ScanLimits::default(), Waker::noop())
        .unwrap_or_else(|e| panic!("grep {input:?}: {e}"))
}

fn wait_done(out: &TaskOutput) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !out.is_done() {
        assert!(Instant::now() < deadline, "grep did not finish");
        thread::sleep(Duration::from_millis(5));
    }
}

/// Run a search to completion and return everything it found.
fn run_grep(input: &str, root: &Path) -> Vec<ResultEntry> {
    let out = start(input, root);
    wait_done(&out);
    out.take_entries()
}

#[test]
fn grep_finds_matches() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("test.rs"), "fn main() {\n    println!(\"hello\");\n}\n").unwrap();
    let entries = run_grep("main", dir.path());
    assert!(!entries.is_empty());
}

#[test]
fn grep_case_insensitive() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.rs"), "Hello World\nhello world\n").unwrap();
    let entries = run_grep("-i HELLO", dir.path());
    assert_eq!(entries.len(), 2);
}

#[test]
fn grep_fixed_string() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "a.b\na+b\n").unwrap();
    // -F treats "a.b" as literal, not regex (. matches any)
    let entries = run_grep("-F a.b", dir.path());
    assert_eq!(entries.len(), 1);
    assert!(entries[0].text.contains("a.b"));
}

#[test]
fn grep_word_boundary() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.rs"), "fn foo()\nfn foobar()\n").unwrap();
    let entries = run_grep("-w foo", dir.path());
    assert_eq!(entries.len(), 1);
    assert!(entries[0].text.contains("fn foo()"));
}

#[test]
fn grep_quoted_pattern() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "hello world\nhello\nworld\n").unwrap();
    let entries = run_grep("\"hello world\"", dir.path());
    assert_eq!(entries.len(), 1);
}

#[test]
fn grep_combined_flags() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.rs"), "FooBar\nfoo_bar\nfoo\n").unwrap();
    let entries = run_grep("-iw foo", dir.path());
    // matches "foo" (word boundary + case insensitive), not "FooBar" or "foo_bar"
    assert_eq!(entries.len(), 1);
    assert!(entries[0].text.contains("foo"));
}

#[test]
fn grep_respects_gitignore() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join(".git")).unwrap();
    fs::write(dir.path().join(".gitignore"), "ignored/\n").unwrap();
    fs::create_dir(dir.path().join("ignored")).unwrap();
    fs::write(dir.path().join("ignored/file.rs"), "findme\n").unwrap();
    fs::write(dir.path().join("visible.rs"), "findme\n").unwrap();
    let entries = run_grep("findme", dir.path());
    assert_eq!(entries.len(), 1);
    assert!(entries[0].path.ends_with("visible.rs"));
}

#[test]
fn grep_regex_alternation() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "apple\nbanana\ncherry\n").unwrap();
    let entries = run_grep("-E \"apple|cherry\"", dir.path());
    assert_eq!(entries.len(), 2);
}

#[test]
fn parse_args_error_on_bad_flag() {
    let result = parse_grep_args("-Z pattern");
    assert!(result.is_err());
}

#[test]
fn parse_args_no_pattern() {
    let result = parse_grep_args("-i");
    assert!(result.is_err());
}

/// Results come out in path order regardless of the order files were created.
#[test]
fn grep_results_are_in_path_order() {
    let dir = TempDir::new().unwrap();
    let names = [
        "src/zeta.rs",
        "src/alpha.rs",
        "docs/guide.md",
        "src/mid/beta.rs",
        "build.rs",
    ];
    for name in names {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "// TODO: tidy\nfn f() {}\n").unwrap();
    }
    let found: Vec<String> = run_grep("TODO", dir.path())
        .iter()
        .map(|e| e.path.strip_prefix(dir.path()).unwrap().to_string_lossy().to_string())
        .collect();
    assert_eq!(
        found,
        [
            "build.rs",
            "docs/guide.md",
            "src/alpha.rs",
            "src/mid/beta.rs",
            "src/zeta.rs"
        ]
    );
}

/// A Rust module of `count` functions, each logging through `log::info!`.
fn logging_module(count: usize) -> String {
    (0..count)
        .map(|i| {
            format!(
                "/// Step {i}.\nfn step_{i}(ctx: &Context) {{\n    log::info!(\"step {i}: {{}}\", ctx.name());\n}}\n"
            )
        })
        .collect()
}

/// Every match is reported: no per-file limit (was 10) and no total limit (was 1000).
#[test]
fn grep_reports_every_match() {
    let dir = TempDir::new().unwrap();
    for name in ["src/a.rs", "src/b.rs", "src/c.rs"] {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, logging_module(500)).unwrap();
    }
    let out = start("log::info!", dir.path());
    wait_done(&out);
    let progress = out.progress();
    assert_eq!(out.take_entries().len(), 1500);
    assert_eq!(progress.matches(), 1500);
    assert_eq!(progress.state(), TaskState::Done);
}

/// Progress counts every line checked, matching or not.
#[test]
fn grep_counts_checked_lines() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.rs"), logging_module(100)).unwrap();
    fs::write(dir.path().join("README.md"), "# Notes\n\nNothing to see.\n").unwrap();
    let out = start("log::info!", dir.path());
    wait_done(&out);
    assert_eq!(out.progress().lines(), 400 + 3);
}

/// A cancelled search stops before scanning anything more and reads as Stopped.
#[test]
fn cancelled_grep_stops_scanning() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.rs"), logging_module(2_000)).unwrap();
    let out = TaskOutput::new();
    out.cancel();
    let re = parse_pattern("log::info!").unwrap();
    crate::grep_worker::run(
        &re,
        &[(dir.path().to_path_buf(), Effective::default())],
        &out,
        &Waker::noop(),
    );
    let progress = out.progress();
    assert_eq!((progress.lines(), progress.matches()), (0, 0));
    assert_eq!(progress.state(), TaskState::Stopped);
}

/// Bad patterns are rejected before a worker starts.
#[test]
fn invalid_pattern_is_rejected_up_front() {
    let dir = TempDir::new().unwrap();
    let err = grep_async(
        "fn (",
        &[dir.path().to_path_buf()],
        &ScanLimits::default(),
        Waker::noop(),
    )
    .err();
    assert!(err.is_some_and(|e| e.contains("Invalid regex")));
}

#[test]
fn grep_skips_the_roots_ignore_entries() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("vendor/lib")).unwrap();
    fs::write(dir.path().join("vendor/lib/a.rs"), "needle\n").unwrap();
    fs::write(dir.path().join("b.rs"), "needle\n").unwrap();
    let mut limits = Effective::default();
    let skip = crate::scan::change::ListOp::Add(vec!["vendor".to_string()]);
    limits
        .apply(
            &crate::scan::change::Change::Ignore(skip),
            crate::scan::layer::Layer::User,
        )
        .unwrap();
    let out = TaskOutput::new();
    let re = parse_pattern("needle").unwrap();
    crate::grep_worker::run(&re, &[(dir.path().to_path_buf(), limits)], &out, &Waker::noop());
    let files: Vec<_> = out.take_entries().into_iter().map(|e| e.path).collect();
    assert_eq!(files, [dir.path().join("b.rs")]);
}
