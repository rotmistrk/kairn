//! A workspace folder that is not a repository itself but holds several
//! (`service/`, and `libs/shared/` two levels down): git features work in
//! each one, on the repository that holds the file.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fixtures::tabs::open;
use helpers::TestHarness;
use txv_core::event::{KeyCode, KeyMod};

fn write(root: &Path, rel: &str, content: &str) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    std::fs::write(full, content).unwrap_or_else(|e| panic!("write {rel}: {e}"));
}

/// A repository at `dir` with `files` committed as "initial".
fn repo_with(dir: &Path, files: &[(&str, &str)]) -> git2::Repository {
    let repo = git2::Repository::init(dir).unwrap_or_else(|e| panic!("init: {e}"));
    let mut config = repo.config().unwrap_or_else(|e| panic!("config: {e}"));
    config.set_str("user.name", "Test").unwrap_or_else(|e| panic!("{e}"));
    config
        .set_str("user.email", "test@example.com")
        .unwrap_or_else(|e| panic!("{e}"));
    let mut index = repo.index().unwrap_or_else(|e| panic!("index: {e}"));
    for (rel, content) in files {
        write(dir, rel, content);
        index.add_path(Path::new(rel)).unwrap_or_else(|e| panic!("add: {e}"));
    }
    index.write().unwrap_or_else(|e| panic!("{e}"));
    let tree_id = index.write_tree().unwrap_or_else(|e| panic!("{e}"));
    {
        let tree = repo.find_tree(tree_id).unwrap_or_else(|e| panic!("{e}"));
        let sig = repo.signature().unwrap_or_else(|e| panic!("{e}"));
        repo.commit(Some("HEAD"), &sig, &sig, "initial", &tree, &[])
            .unwrap_or_else(|e| panic!("commit: {e}"));
    }
    repo
}

const HANDLER: &str = "\
pub fn handle(req: &Request) -> Response {
    let user = req.user();
    Response::ok(user.name())
}
";

const RETRY: &str = "\
pub fn retry<T>(attempts: u32, f: impl Fn() -> Option<T>) -> Option<T> {
    (0..attempts).find_map(|_| f())
}
";

struct Workspace {
    _dir: tempfile::TempDir,
    root: PathBuf,
    service: git2::Repository,
    shared: git2::Repository,
}

fn workspace() -> Workspace {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    let service = repo_with(&root.join("service"), &[("src/handler.rs", HANDLER)]);
    let shared = repo_with(&root.join("libs/shared"), &[("src/retry.rs", RETRY)]);
    write(&root, "NOTES.md", "# Workspace\n\nTwo repositories live here.\n");
    Workspace {
        _dir: dir,
        root,
        service,
        shared,
    }
}

fn harness(root: &Path) -> TestHarness {
    let mut h = TestHarness::with_size(root, 120, 40);
    h.run_cycles(2);
    h
}

fn key(h: &mut TestHarness, code: KeyCode, mods: KeyMod) {
    h.inject_key(code, mods);
    h.run_cycles(2);
}

fn mx(h: &mut TestHarness, cmd: &str) {
    key(h, KeyCode::Char('x'), KeyMod::ALT);
    h.inject_str(cmd);
    key(h, KeyCode::Enter, KeyMod::default());
}

fn wait_for_screen(h: &mut TestHarness, text: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !h.contains(text) {
        assert!(Instant::now() < deadline, "never showed {text:?}:\n{}", h.screen_text());
        std::thread::sleep(Duration::from_millis(10));
        h.run_cycles(1);
    }
}

fn head_message(repo: &git2::Repository) -> String {
    let commit = repo
        .head()
        .and_then(|h| h.peel_to_commit())
        .unwrap_or_else(|e| panic!("head: {e}"));
    commit.message().unwrap_or_default().to_string()
}

fn is_staged(repo: &git2::Repository, rel: &str) -> bool {
    let mut index = repo.index().unwrap_or_else(|e| panic!("index: {e}"));
    // kairn wrote the index file; reload it from disk.
    index.read(true).unwrap_or_else(|e| panic!("read index: {e}"));
    let head = repo
        .head()
        .and_then(|h| h.peel_to_tree())
        .unwrap_or_else(|e| panic!("{e}"));
    let in_head = head.get_path(Path::new(rel)).ok().map(|e| e.id());
    index.get_path(Path::new(rel), 0).map(|e| e.id) != in_head
}

#[test]
fn stage_and_commit_go_to_the_repository_holding_the_file() {
    let ws = workspace();
    write(
        &ws.root,
        "libs/shared/src/retry.rs",
        &format!("{RETRY}\n/// Retries with backoff.\npub fn backoff() {{}}\n"),
    );
    write(&ws.root, "service/src/handler.rs", &format!("{HANDLER}// TODO: auth\n"));
    let mut h = harness(&ws.root);
    mx(&mut h, "git-stage libs/shared/src/retry.rs");
    assert!(is_staged(&ws.shared, "src/retry.rs"), "staged in the nested repository");
    assert!(!is_staged(&ws.service, "src/handler.rs"), "other repository untouched");

    mx(&mut h, "git-commit Add backoff helper");
    assert_eq!(head_message(&ws.shared), "Add backoff helper");
    assert_eq!(head_message(&ws.service), "initial", "nothing was staged there");
    assert!(h.contains("Committed in"), "{}", h.screen_text());
}

#[test]
fn commit_with_nothing_staged_is_refused() {
    let ws = workspace();
    let mut h = harness(&ws.root);
    mx(&mut h, "git-commit Empty");
    assert!(h.contains("Nothing staged"), "{}", h.screen_text());
    assert_eq!(head_message(&ws.service), "initial");
    assert_eq!(head_message(&ws.shared), "initial");
}

#[test]
fn log_lists_commits_of_every_repository() {
    let ws = workspace();
    let mut h = harness(&ws.root);
    mx(&mut h, "log");
    key(&mut h, KeyCode::F(5), KeyMod::default());
    wait_for_screen(&mut h, "initial");
    let rows = (0..40).filter(|&y| h.row(y).contains("initial")).count();
    assert_eq!(rows, 2, "one initial commit per repository:\n{}", h.screen_text());
}

#[test]
fn diff_works_for_a_file_in_a_nested_repository() {
    let ws = workspace();
    write(
        &ws.root,
        "libs/shared/src/retry.rs",
        &RETRY.replace(
            "find_map",
            "filter_map(|_| None::<T>).chain(std::iter::once(None)).find_map",
        ),
    );
    let mut h = harness(&ws.root);
    open(&mut h, &ws.root.join("libs/shared/src/retry.rs"));
    key(&mut h, KeyCode::F(3), KeyMod::default());
    key(&mut h, KeyCode::Char(':'), KeyMod::default());
    h.inject_str("diff");
    key(&mut h, KeyCode::Enter, KeyMod::default());
    h.run_cycles(3);
    assert!(
        h.contains("[HEAD] retry.rs"),
        "diff view against the nested repository's HEAD:\n{}",
        h.screen_text()
    );
}
