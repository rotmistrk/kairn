//! Git operations — stage, unstage, untrack, commit via git2.
//!
//! File operations act on the repository that contains the file (see
//! `git_repo`), so they work for nested repositories and every workspace root.

use std::path::Path;

use git2::Repository;

use crate::git_repo::repo_for_file;

/// Stage a file (add to index).
pub fn git_stage(path: &Path) -> Result<(), String> {
    let (repo, rel) = repo_for_file(path)?;
    let mut index = repo.index().map_err(|e| format!("git index: {e}"))?;
    index.add_path(&rel).map_err(|e| format!("git add: {e}"))?;
    index.write().map_err(|e| format!("git write index: {e}"))?;
    Ok(())
}

/// Unstage a file (reset index entry to HEAD).
pub fn git_unstage(path: &Path) -> Result<(), String> {
    let (repo, rel) = repo_for_file(path)?;
    let mut index = repo.index().map_err(|e| format!("git index: {e}"))?;
    // Try to get the entry from HEAD tree
    let head_entry = repo
        .head()
        .ok()
        .and_then(|h| h.peel_to_tree().ok())
        .and_then(|t| t.get_path(&rel).ok());
    match head_entry {
        Some(entry) => {
            let ie = git2::IndexEntry {
                ctime: git2::IndexTime::new(0, 0),
                mtime: git2::IndexTime::new(0, 0),
                dev: 0,
                ino: 0,
                mode: entry.filemode() as u32,
                uid: 0,
                gid: 0,
                file_size: 0,
                id: entry.id(),
                flags: 0,
                flags_extended: 0,
                path: rel.to_string_lossy().as_bytes().to_vec(),
            };
            index.add(&ie).map_err(|e| format!("git reset entry: {e}"))?;
        }
        None => {
            // File not in HEAD — remove from index entirely
            index.remove_path(&rel).map_err(|e| format!("git remove: {e}"))?;
        }
    }
    index.write().map_err(|e| format!("git write index: {e}"))?;
    Ok(())
}

/// Untrack a file (remove from index without deleting working copy).
pub fn git_untrack(path: &Path) -> Result<(), String> {
    let (repo, rel) = repo_for_file(path)?;
    let mut index = repo.index().map_err(|e| format!("git index: {e}"))?;
    index.remove_path(&rel).map_err(|e| format!("git remove: {e}"))?;
    index.write().map_err(|e| format!("git write index: {e}"))?;
    Ok(())
}

/// Whether the repository at `repo_dir` has staged changes (index differs from HEAD).
pub fn has_staged_changes(repo_dir: &Path) -> Result<bool, String> {
    let repo = Repository::open(repo_dir).map_err(|e| format!("git open: {e}"))?;
    let mut index = repo.index().map_err(|e| format!("git index: {e}"))?;
    let staged = index.write_tree().map_err(|e| format!("git write tree: {e}"))?;
    let head_tree = repo.head().and_then(|h| h.peel_to_tree()).map(|t| t.id());
    match head_tree {
        Ok(head) => Ok(head != staged),
        // No commits yet: anything in the index is staged.
        Err(_) => Ok(!index.is_empty()),
    }
}

/// Commit the staged changes of the repository at `repo_dir`. Refuses when
/// nothing is staged, like `git commit`.
pub fn git_commit(repo_dir: &Path, message: &str) -> Result<(), String> {
    if !has_staged_changes(repo_dir)? {
        return Err(format!("{}: nothing staged to commit", repo_dir.display()));
    }
    let repo = Repository::open(repo_dir).map_err(|e| format!("git open: {e}"))?;
    let sig = repo.signature().map_err(|e| format!("git signature: {e}"))?;
    let mut index = repo.index().map_err(|e| format!("git index: {e}"))?;
    let tree_oid = index.write_tree().map_err(|e| format!("git write tree: {e}"))?;
    let tree = repo.find_tree(tree_oid).map_err(|e| format!("git find tree: {e}"))?;
    let parents: Vec<git2::Commit> = match repo.head() {
        Ok(head) => {
            let commit = head.peel_to_commit().map_err(|e| format!("git head commit: {e}"))?;
            vec![commit]
        }
        Err(_) => vec![], // Initial commit
    };
    let parent_refs: Vec<&git2::Commit> = parents.iter().collect();
    repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &parent_refs)
        .map_err(|e| format!("git commit: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn init_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        git2::Repository::init(dir.path()).unwrap();
        // Configure user for commits
        let repo = git2::Repository::open(dir.path()).unwrap();
        let mut config = repo.config().unwrap();
        config.set_str("user.name", "Test").unwrap();
        config.set_str("user.email", "test@test.com").unwrap();
        dir
    }

    #[test]
    fn stage_new_file() {
        let dir = init_repo();
        fs::write(dir.path().join("a.txt"), "hello").unwrap();
        assert!(git_stage(&dir.path().join("a.txt")).is_ok());
        // Verify it's in the index
        let repo = git2::Repository::open(dir.path()).unwrap();
        let index = repo.index().unwrap();
        assert!(index.get_path(Path::new("a.txt"), 0).is_some());
    }

    #[test]
    fn unstage_removes_from_index() {
        let dir = init_repo();
        fs::write(dir.path().join("b.txt"), "data").unwrap();
        git_stage(&dir.path().join("b.txt")).unwrap();
        git_commit(dir.path(), "init").unwrap();
        // Modify and stage
        fs::write(dir.path().join("b.txt"), "changed").unwrap();
        git_stage(&dir.path().join("b.txt")).unwrap();
        // Unstage should reset to HEAD version
        assert!(git_unstage(&dir.path().join("b.txt")).is_ok());
    }

    #[test]
    fn unstage_new_file_removes_entirely() {
        let dir = init_repo();
        fs::write(dir.path().join("new.txt"), "x").unwrap();
        git_stage(&dir.path().join("new.txt")).unwrap();
        assert!(git_unstage(&dir.path().join("new.txt")).is_ok());
        let repo = git2::Repository::open(dir.path()).unwrap();
        let index = repo.index().unwrap();
        assert!(index.get_path(Path::new("new.txt"), 0).is_none());
    }

    #[test]
    fn untrack_removes_from_index() {
        let dir = init_repo();
        fs::write(dir.path().join("c.txt"), "data").unwrap();
        git_stage(&dir.path().join("c.txt")).unwrap();
        assert!(git_untrack(&dir.path().join("c.txt")).is_ok());
        let repo = git2::Repository::open(dir.path()).unwrap();
        let index = repo.index().unwrap();
        assert!(index.get_path(Path::new("c.txt"), 0).is_none());
        // File still exists on disk
        assert!(dir.path().join("c.txt").exists());
    }

    #[test]
    fn commit_creates_head() {
        let dir = init_repo();
        fs::write(dir.path().join("d.txt"), "data").unwrap();
        git_stage(&dir.path().join("d.txt")).unwrap();
        assert!(git_commit(dir.path(), "first commit").is_ok());
        let repo = git2::Repository::open(dir.path()).unwrap();
        let head = repo.head().unwrap();
        let commit = head.peel_to_commit().unwrap();
        assert_eq!(commit.message(), Some("first commit"));
    }

    #[test]
    fn commit_with_nothing_staged_is_refused() {
        let dir = init_repo();
        fs::write(dir.path().join("e.txt"), "data").unwrap();
        git_stage(&dir.path().join("e.txt")).unwrap();
        git_commit(dir.path(), "first").unwrap();
        let err = git_commit(dir.path(), "empty").unwrap_err();
        assert!(err.contains("nothing staged"), "{err}");
        let repo = git2::Repository::open(dir.path()).unwrap();
        assert_eq!(repo.head().unwrap().peel_to_commit().unwrap().message(), Some("first"));
    }

    #[test]
    fn stage_file_in_nested_repository() {
        let ws = tempfile::tempdir().unwrap();
        let inner = ws.path().join("libs/txv");
        fs::create_dir_all(&inner).unwrap();
        git2::Repository::init(&inner).unwrap();
        fs::write(inner.join("lib.rs"), "pub fn f() {}\n").unwrap();
        git_stage(&inner.join("lib.rs")).unwrap();
        let index = git2::Repository::open(&inner).unwrap().index().unwrap();
        assert!(index.get_path(Path::new("lib.rs"), 0).is_some());
    }

    #[test]
    fn stage_nonexistent_file_errors() {
        let dir = init_repo();
        let result = git_stage(&dir.path().join("nope.txt"));
        assert!(result.is_err());
    }
}
