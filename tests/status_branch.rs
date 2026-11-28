//! The status-bar branch follows the file tab: it shows the branch of the
//! repository holding the active file, the short commit id when detached,
//! and picks up a checkout made outside kairn.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fixtures::tabs::open;
use helpers::TestHarness;

const HEIGHT: u16 = 40;
/// Wide enough that the branch fits next to a status message (the branch
/// has the lowest status-bar priority and is hidden first when space runs out).
const WIDTH: u16 = 160;

fn write(root: &Path, rel: &str, content: &str) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    std::fs::write(full, content).unwrap_or_else(|e| panic!("write {rel}: {e}"));
}

/// A repository at `dir` with one committed file, on `branch`. Returns the commit id.
fn repo_on_branch(dir: &Path, rel: &str, content: &str, branch: &str) -> git2::Oid {
    let repo = git2::Repository::init(dir).unwrap_or_else(|e| panic!("init: {e}"));
    write(dir, rel, content);
    let mut index = repo.index().unwrap_or_else(|e| panic!("index: {e}"));
    index.add_path(Path::new(rel)).unwrap_or_else(|e| panic!("add: {e}"));
    index.write().unwrap_or_else(|e| panic!("{e}"));
    let tree = repo
        .find_tree(index.write_tree().unwrap_or_else(|e| panic!("{e}")))
        .unwrap_or_else(|e| panic!("{e}"));
    let sig = git2::Signature::now("Test", "test@example.com").unwrap_or_else(|e| panic!("{e}"));
    let refname = format!("refs/heads/{branch}");
    repo.commit(Some(&refname), &sig, &sig, "initial", &tree, &[])
        .and_then(|oid| repo.set_head(&refname).map(|()| oid))
        .unwrap_or_else(|e| panic!("commit on {branch}: {e}"))
}

fn status_row(h: &TestHarness) -> String {
    h.row(HEIGHT - 1)
}

fn wait_for_status(h: &mut TestHarness, text: &str) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !status_row(h).contains(text) {
        assert!(
            Instant::now() < deadline,
            "status bar never showed {text:?}: {}",
            status_row(h)
        );
        std::thread::sleep(Duration::from_millis(50));
        h.run_cycles(1);
    }
}

struct Workspace {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

/// `service/` on main, `libs/shared/` on feature/backoff, `vendor/pinned/` detached.
fn workspace() -> (Workspace, git2::Oid) {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    repo_on_branch(&root.join("service"), "src/handler.rs", "pub fn handle() {}\n", "main");
    repo_on_branch(
        &root.join("libs/shared"),
        "src/retry.rs",
        "pub fn retry() {}\n",
        "feature/backoff",
    );
    let pinned = repo_on_branch(&root.join("vendor/pinned"), "lib.rs", "pub const V: u32 = 3;\n", "main");
    let repo = git2::Repository::open(root.join("vendor/pinned")).unwrap_or_else(|e| panic!("{e}"));
    repo.set_head_detached(pinned).unwrap_or_else(|e| panic!("detach: {e}"));
    (Workspace { _dir: dir, root }, pinned)
}

#[test]
fn branch_follows_the_active_file_tab() {
    let (ws, pinned) = workspace();
    let mut h = TestHarness::with_size(&ws.root, WIDTH, HEIGHT);
    h.run_cycles(2);
    assert!(
        !status_row(&h).contains("main"),
        "workspace folder is no repository: {}",
        status_row(&h)
    );

    open(&mut h, &ws.root.join("service/src/handler.rs"));
    wait_for_status(&mut h, " main");
    open(&mut h, &ws.root.join("libs/shared/src/retry.rs"));
    wait_for_status(&mut h, "feature/backoff");
    open(&mut h, &ws.root.join("vendor/pinned/lib.rs"));
    let short: String = pinned.to_string().chars().take(7).collect();
    wait_for_status(&mut h, &short);
    // Back to the first tab: its repository's branch again.
    open(&mut h, &ws.root.join("service/src/handler.rs"));
    wait_for_status(&mut h, " main");
}

#[test]
fn checkout_outside_kairn_shows_up() {
    let (ws, _) = workspace();
    let mut h = TestHarness::with_size(&ws.root, WIDTH, HEIGHT);
    h.run_cycles(2);
    open(&mut h, &ws.root.join("service/src/handler.rs"));
    wait_for_status(&mut h, " main");
    let repo = git2::Repository::open(ws.root.join("service")).unwrap_or_else(|e| panic!("{e}"));
    let head = repo
        .head()
        .and_then(|r| r.peel_to_commit())
        .unwrap_or_else(|e| panic!("{e}"));
    repo.branch("release/2.1", &head, false)
        .unwrap_or_else(|e| panic!("branch: {e}"));
    repo.set_head("refs/heads/release/2.1")
        .unwrap_or_else(|e| panic!("checkout: {e}"));
    wait_for_status(&mut h, "release/2.1");
}
