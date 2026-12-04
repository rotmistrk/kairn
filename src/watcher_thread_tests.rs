// Marker for mcp-lint: #[cfg(test)]
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use super::WatcherThread;

/// A watcher setup that never finishes (fseventsd stalled) does not hold
/// up the caller, neither when the watcher is made nor when it is dropped.
#[test]
fn a_stalled_setup_blocks_neither_spawn_nor_drop() {
    let (release, wait) = channel::<()>();
    let started = Instant::now();
    let watcher = WatcherThread::spawn("stalled-test", move || {
        let _ = wait.recv();
        None
    });
    drop(watcher);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "took {:?}",
        started.elapsed()
    );
    let _ = release.send(());
}
