// Marker for mcp-lint: #[cfg(test)]
use std::thread;
use std::time::Duration;

use super::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn grep_finds_matches() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("test.rs"), "fn main() {\n    println!(\"hello\");\n}\n").unwrap();
    let state = grep_async("main", dir.path(), Waker::noop());
    thread::sleep(Duration::from_millis(100));
    let entries = state.take_entries();
    assert!(!entries.is_empty());
    assert!(state.is_done());
}

#[test]
fn grep_case_insensitive() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.rs"), "Hello World\nhello world\n").unwrap();
    let state = grep_async("-i HELLO", dir.path(), Waker::noop());
    thread::sleep(Duration::from_millis(100));
    let entries = state.take_entries();
    assert_eq!(entries.len(), 2);
}

#[test]
fn grep_fixed_string() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "a.b\na+b\n").unwrap();
    // -F treats "a.b" as literal, not regex (. matches any)
    let state = grep_async("-F a.b", dir.path(), Waker::noop());
    thread::sleep(Duration::from_millis(100));
    let entries = state.take_entries();
    assert_eq!(entries.len(), 1);
    assert!(entries[0].text.contains("a.b"));
}

#[test]
fn grep_word_boundary() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.rs"), "fn foo()\nfn foobar()\n").unwrap();
    let state = grep_async("-w foo", dir.path(), Waker::noop());
    thread::sleep(Duration::from_millis(100));
    let entries = state.take_entries();
    assert_eq!(entries.len(), 1);
    assert!(entries[0].text.contains("fn foo()"));
}

#[test]
fn grep_quoted_pattern() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "hello world\nhello\nworld\n").unwrap();
    let state = grep_async("\"hello world\"", dir.path(), Waker::noop());
    thread::sleep(Duration::from_millis(100));
    let entries = state.take_entries();
    assert_eq!(entries.len(), 1);
}

#[test]
fn grep_combined_flags() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.rs"), "FooBar\nfoo_bar\nfoo\n").unwrap();
    let state = grep_async("-iw foo", dir.path(), Waker::noop());
    thread::sleep(Duration::from_millis(100));
    let entries = state.take_entries();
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
    let state = grep_async("findme", dir.path(), Waker::noop());
    thread::sleep(Duration::from_millis(100));
    let entries = state.take_entries();
    assert_eq!(entries.len(), 1);
    assert!(entries[0].path.ends_with("visible.rs"));
}

#[test]
fn grep_regex_alternation() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "apple\nbanana\ncherry\n").unwrap();
    let state = grep_async("-E \"apple|cherry\"", dir.path(), Waker::noop());
    thread::sleep(Duration::from_millis(100));
    let entries = state.take_entries();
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
    let state = grep_async("TODO", dir.path(), Waker::noop());
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !state.is_done() {
        assert!(std::time::Instant::now() < deadline, "grep did not finish");
        thread::sleep(Duration::from_millis(10));
    }
    let found: Vec<String> = state
        .take_entries()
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
