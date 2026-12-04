//! GitWatcher — reactive file watching for git status changes.
//! Uses the notify crate to detect changes without polling; the watch runs
//! on a background thread so creating it never blocks.
//! Supports multiple consumers via generation counter.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

use crate::watcher_thread::WatcherThread;

/// Shared generation counter — incremented on each relevant change.
pub struct GitWatcher {
    generation: Arc<AtomicU64>,
    _watcher: WatcherThread,
}

impl GitWatcher {
    /// Create a watcher for the given project root. Returns None when the
    /// root is not in a git repository. The file watch itself starts in the
    /// background (see WatcherThread), so this never blocks.
    pub fn new(root: &Path) -> Option<Self> {
        let git_dir = find_git_dir(root)?;
        let generation = Arc::new(AtomicU64::new(1));
        let gen = generation.clone();
        let gitignore = root.join(".gitignore");
        let watcher = WatcherThread::spawn("git-watcher", move || watch_git(&git_dir, &gitignore, gen));
        Some(Self {
            generation,
            _watcher: watcher,
        })
    }

    /// Current generation number.
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }

    /// Force a generation bump (e.g., on CM_SAVE).
    pub fn signal_change(&self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
    }
}

pub use crate::watch_handle::WatchHandle;

/// The watcher behind GitWatcher: the index, refs and .gitignore, each
/// change bumping `gen`.
fn watch_git(git_dir: &Path, gitignore: &Path, gen: Arc<AtomicU64>) -> Option<RecommendedWatcher> {
    let made = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if let Ok(event) = res {
            if is_relevant(&event) {
                gen.fetch_add(1, Ordering::Relaxed);
            }
        }
    });
    let mut watcher = match made {
        Ok(w) => w,
        Err(e) => {
            log::warn!("git watcher: cannot create: {e}");
            return None;
        }
    };
    // Only watch git internals (cheap, few FDs)
    if let Err(e) = watcher.watch(&git_dir.join("index"), RecursiveMode::NonRecursive) {
        log::warn!("git watcher: cannot watch index: {e}");
    }
    if let Err(e) = watcher.watch(&git_dir.join("refs"), RecursiveMode::NonRecursive) {
        log::warn!("git watcher: cannot watch refs: {e}");
    }
    // Watch .gitignore for rule changes
    if gitignore.exists() {
        if let Err(e) = watcher.watch(gitignore, RecursiveMode::NonRecursive) {
            log::warn!("git watcher: cannot watch .gitignore: {e}");
        }
    }
    Some(watcher)
}

/// Find the .git directory for a given root.
fn find_git_dir(root: &Path) -> Option<PathBuf> {
    let git_path = root.join(".git");
    if git_path.is_dir() {
        return Some(git_path);
    }
    // Handle git worktrees: .git is a file pointing to the real git dir
    if !git_path.is_file() {
        return None;
    }
    let content = std::fs::read_to_string(&git_path).ok()?;
    let stripped = content.strip_prefix("gitdir: ")?;
    let dir = stripped.trim();
    let p = if Path::new(dir).is_absolute() {
        PathBuf::from(dir)
    } else {
        root.join(dir)
    };
    if p.is_dir() {
        Some(p)
    } else {
        None
    }
}

/// Filter out irrelevant events (e.g., .git/objects writes during gc).
fn is_relevant(event: &notify::Event) -> bool {
    use notify::EventKind;
    match &event.kind {
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_) => {
            // Ignore .git/objects and .git/logs (noisy, not status-relevant)
            !event.paths.iter().any(|p| {
                let s = p.to_string_lossy();
                s.contains(".git/objects") || s.contains(".git/logs")
            })
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn new_returns_none_without_git() {
        let dir = tempfile::tempdir().unwrap();
        assert!(GitWatcher::new(dir.path()).is_none());
    }

    #[test]
    fn new_returns_some_with_git() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        fs::write(dir.path().join(".git/index"), "").unwrap();
        let watcher = GitWatcher::new(dir.path());
        assert!(watcher.is_some());
    }

    #[test]
    fn handle_returns_false_initially() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        fs::write(dir.path().join(".git/index"), "").unwrap();
        let watcher = Arc::new(GitWatcher::new(dir.path()).unwrap());
        let mut handle = WatchHandle::new(watcher);
        assert!(!handle.has_changes());
    }

    #[test]
    fn signal_change_detected_by_handle() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        fs::write(dir.path().join(".git/index"), "").unwrap();
        let watcher = Arc::new(GitWatcher::new(dir.path()).unwrap());
        let mut handle = WatchHandle::new(watcher.clone());
        watcher.signal_change();
        assert!(handle.has_changes());
        // Second call should be false (no new changes)
        assert!(!handle.has_changes());
    }

    #[test]
    fn multiple_handles_see_same_change() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        fs::write(dir.path().join(".git/index"), "").unwrap();
        let watcher = Arc::new(GitWatcher::new(dir.path()).unwrap());
        let mut h1 = WatchHandle::new(watcher.clone());
        let mut h2 = WatchHandle::new(watcher.clone());
        watcher.signal_change();
        assert!(h1.has_changes());
        assert!(h2.has_changes());
    }

    /// The watch is set up in the background; once it is, a change to the
    /// index bumps the generation. The index is touched until that happens
    /// (the first touch may come before the watch started).
    #[test]
    fn a_change_to_the_index_bumps_the_generation() {
        use std::thread::sleep;
        use std::time::{Duration, Instant};
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::create_dir_all(root.join(".git/refs")).unwrap();
        fs::write(root.join(".git/index"), "").unwrap();
        let watcher = GitWatcher::new(&root).unwrap();
        let start = watcher.generation();
        let deadline = Instant::now() + Duration::from_secs(20);
        let mut n = 0;
        while watcher.generation() == start && Instant::now() < deadline {
            n += 1;
            fs::write(root.join(".git/index"), format!("index {n}")).unwrap();
            sleep(Duration::from_millis(200));
        }
        assert!(watcher.generation() > start, "no change seen after {n} writes");
    }
}
