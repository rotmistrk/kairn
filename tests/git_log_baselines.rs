//! Log tab: repository filter (`r`, `:log -r`), paging (`m`), and
//! per-repository baselines (b/B/t/T, `:git-base`) that the Git panel uses.
//!
//! Workspace folder (no repository itself) with `service/` and
//! `libs/shared/`, whose commits interleave in time.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use helpers::TestHarness;
use txv_core::event::{KeyCode, KeyMod};

/// Commit times: service at T+1h, T+3h, T+5h; shared at T+2h, T+4h, T+6h.
const T: i64 = 1_767_000_000;
const HOUR: i64 = 3600;

fn write(root: &Path, rel: &str, content: &str) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    std::fs::write(full, content).unwrap_or_else(|e| panic!("write {rel}: {e}"));
}

/// Commit `rel` with `content` at `time`; returns the short id.
fn commit(repo: &git2::Repository, rel: &str, content: &str, time: i64, message: &str) -> String {
    let dir = repo.workdir().unwrap_or_else(|| panic!("workdir")).to_path_buf();
    write(&dir, rel, content);
    let mut index = repo.index().unwrap_or_else(|e| panic!("index: {e}"));
    index.add_path(Path::new(rel)).unwrap_or_else(|e| panic!("add: {e}"));
    index.write().unwrap_or_else(|e| panic!("{e}"));
    let tree = repo
        .find_tree(index.write_tree().unwrap_or_else(|e| panic!("{e}")))
        .unwrap_or_else(|e| panic!("{e}"));
    let sig =
        git2::Signature::new("Test", "test@example.com", &git2::Time::new(time, 0)).unwrap_or_else(|e| panic!("{e}"));
    let parent = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    let oid = repo
        .commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
        .unwrap_or_else(|e| panic!("commit: {e}"));
    oid.to_string().chars().take(7).collect()
}

struct Workspace {
    _dir: tempfile::TempDir,
    root: PathBuf,
    /// Short ids in commit order.
    service: Vec<String>,
    shared: Vec<String>,
}

fn workspace() -> Workspace {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    let service = git2::Repository::init(root.join("service")).unwrap_or_else(|e| panic!("{e}"));
    let shared = git2::Repository::init(root.join("libs/shared")).unwrap_or_else(|e| panic!("{e}"));
    let mut ids = (Vec::new(), Vec::new());
    for i in 0..3 {
        let s = format!("pub fn handle_v{i}() {{}}\n");
        ids.0.push(commit(
            &service,
            "src/handler.rs",
            &s,
            T + (2 * i + 1) * HOUR,
            &format!("service step {i}"),
        ));
        let l = format!("pub fn retry_v{i}() {{}}\n");
        ids.1.push(commit(
            &shared,
            "src/retry.rs",
            &l,
            T + (2 * i + 2) * HOUR,
            &format!("shared step {i}"),
        ));
    }
    Workspace {
        _dir: dir,
        root,
        service: ids.0,
        shared: ids.1,
    }
}

fn harness(root: &Path) -> TestHarness {
    let mut h = TestHarness::with_size(root, 140, 40);
    h.run_cycles(2);
    h
}

fn key(h: &mut TestHarness, ch: char) {
    h.inject_key(KeyCode::Char(ch), KeyMod::default());
    h.run_cycles(2);
}

fn mx(h: &mut TestHarness, cmd: &str) {
    h.inject_key(KeyCode::Char('x'), KeyMod::ALT);
    h.run_cycles(1);
    h.inject_str(cmd);
    h.inject_key(KeyCode::Enter, KeyMod::default());
    h.run_cycles(2);
}

fn wait_for_screen(h: &mut TestHarness, text: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !h.contains(text) {
        assert!(Instant::now() < deadline, "never showed {text:?}:\n{}", h.screen_text());
        std::thread::sleep(Duration::from_millis(10));
        h.run_cycles(1);
    }
}

/// Open the Log tab zoomed and wait until it shows `status`.
fn open_log(h: &mut TestHarness, arg: &str, status: &str) {
    mx(h, &format!("log {arg}").trim().to_string());
    h.inject_key(KeyCode::F(5), KeyMod::default());
    h.run_cycles(2);
    wait_for_screen(h, status);
}

fn base_of(h: &TestHarness, repo: &Path) -> Option<String> {
    let key = repo.canonicalize().unwrap_or_else(|e| panic!("{e}"));
    h.state.diff_base().get(&key).cloned()
}

#[test]
fn r_cycles_the_repository_filter() {
    let ws = workspace();
    let mut h = harness(&ws.root);
    open_log(&mut h, "", "all repositories · 6 commits");
    key(&mut h, 'r');
    wait_for_screen(&mut h, "libs/shared · 3 commits");
    assert!(!h.contains("service step"), "{}", h.screen_text());
    key(&mut h, 'r');
    wait_for_screen(&mut h, "service · 3 commits");
    key(&mut h, 'r');
    wait_for_screen(&mut h, "all repositories · 6 commits");
}

#[test]
fn log_dash_r_shows_one_repository() {
    let ws = workspace();
    let mut h = harness(&ws.root);
    open_log(&mut h, "-r shared", "libs/shared · 3 commits");
    assert!(
        h.contains("shared step 2") && !h.contains("service step"),
        "{}",
        h.screen_text()
    );
}

#[test]
fn m_loads_more_commits() {
    let ws = workspace();
    let repo = git2::Repository::open(ws.root.join("service")).unwrap_or_else(|e| panic!("{e}"));
    for i in 0..247 {
        commit(
            &repo,
            "CHANGELOG.md",
            &format!("# Changes\n\n- release {i}\n"),
            T + 10 * HOUR + i,
            &format!("release {i}"),
        );
    }
    let mut h = harness(&ws.root);
    open_log(&mut h, "-r service", "service · 200 commits   m: 400 more");
    key(&mut h, 'm');
    wait_for_screen(&mut h, "service · 250 commits");
    assert!(!h.contains("m: 400 more"), "everything loaded:\n{}", h.screen_text());
}

#[test]
fn b_and_capital_b_set_and_clear_one_repository() {
    let ws = workspace();
    let mut h = harness(&ws.root);
    open_log(&mut h, "", "all repositories · 6 commits");
    // Newest first: shared 2, service 2, shared 1, service 1, ...
    key(&mut h, 'j');
    key(&mut h, 'j');
    key(&mut h, 'j');
    key(&mut h, 'b');
    assert_eq!(base_of(&h, &ws.root.join("service")), Some(ws.service[1].clone()));
    assert_eq!(
        base_of(&h, &ws.root.join("libs/shared")),
        None,
        "other repository untouched"
    );
    assert!(h.contains("▶"), "baseline marked in the log:\n{}", h.screen_text());
    key(&mut h, 'B');
    assert_eq!(base_of(&h, &ws.root.join("service")), None);
}

#[test]
fn t_baselines_every_repository_at_that_time_and_capital_t_clears() {
    let ws = workspace();
    let mut h = harness(&ws.root);
    open_log(&mut h, "", "all repositories · 6 commits");
    // service step 1 (T+3h): shared's last commit not newer is step 0 (T+2h).
    key(&mut h, 'j');
    key(&mut h, 'j');
    key(&mut h, 'j');
    key(&mut h, 't');
    assert_eq!(base_of(&h, &ws.root.join("service")), Some(ws.service[1].clone()));
    assert_eq!(base_of(&h, &ws.root.join("libs/shared")), Some(ws.shared[0].clone()));
    key(&mut h, 'T');
    assert!(h.state.diff_base().is_empty());
}

#[test]
fn git_panel_compares_each_repository_with_its_own_baseline() {
    let ws = workspace();
    let mut h = harness(&ws.root);
    // service against its first commit: handler.rs changed since; shared has no baseline.
    mx(&mut h, &format!("git-base {}", ws.service[0]));
    assert_eq!(
        base_of(&h, &ws.root.join("service")),
        Some(ws.service[0].clone()),
        "repository found by commit"
    );
    h.inject_key(KeyCode::F(2), KeyMod::default());
    h.run_cycles(2);
    if let Some(p) = fixtures::tabs::desktop(&mut h).panel_mut(0) {
        p.set_active(1);
    }
    wait_for_screen(&mut h, "service/src/handler.rs");
    assert!(
        !h.contains("retry.rs"),
        "shared is clean against its working tree:\n{}",
        h.screen_text()
    );
}
