//! WatcherThread — a file watcher set up and kept on its own thread.
//!
//! Setting up a watcher can block: on macOS, `notify` talks to the
//! fseventsd service when a watch starts and stops, and when that service
//! is busy (many processes starting watchers at once) the call waits
//! indefinitely. So the watcher is created, used and dropped on a thread of
//! its own; kairn's startup and its tests never wait for it. The thread
//! ends when the WatcherThread is dropped.

use std::sync::mpsc::{channel, Sender};
use std::thread;

use notify::RecommendedWatcher;

/// Keeps a watcher alive on a background thread.
pub struct WatcherThread {
    _stop: Sender<()>,
}

impl WatcherThread {
    /// Run `setup` on a new thread named `name`, keep the watcher it
    /// returns until this value is dropped. `setup` logs its own failures.
    pub fn spawn(name: &str, setup: impl FnOnce() -> Option<RecommendedWatcher> + Send + 'static) -> Self {
        let (stop, stopped) = channel::<()>();
        let label = name.to_string();
        let started = thread::Builder::new().name(label.clone()).spawn(move || {
            let watcher = setup();
            // Blocks until the sender is dropped (recv then returns Err).
            let _ = stopped.recv();
            drop(watcher);
        });
        if let Err(e) = started {
            log::warn!("{label}: cannot start the watcher thread: {e}");
        }
        Self { _stop: stop }
    }
}

#[cfg(test)]
#[path = "watcher_thread_tests.rs"]
mod tests;
