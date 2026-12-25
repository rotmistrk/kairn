//! Async git status collection — runs on background thread, pollable from UI.

use std::mem;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use txv_core::run::Waker;

use crate::git_status_nodes::compute_git_nodes;
use crate::git_status_params::GitStatusParams;
use crate::perf::global as perf;
use crate::views::git_changes::change_node::ChangeNode;

/// Shared state for an in-flight git status task.
pub(crate) struct GitStatusTask {
    nodes: Mutex<Vec<ChangeNode>>,
    done: AtomicBool,
    cancelled: AtomicBool,
}

impl GitStatusTask {
    pub(crate) fn is_done(&self) -> bool {
        self.done.load(Ordering::Relaxed)
    }

    pub(crate) fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub(crate) fn take_nodes(&self) -> Vec<ChangeNode> {
        self.nodes.lock().map(|mut v| mem::take(&mut *v)).unwrap_or_default()
    }

    fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
}

/// Spawn async git status collection. Returns shared task handle.
pub(crate) fn git_status_async(params: GitStatusParams, waker: Waker) -> Arc<GitStatusTask> {
    let task = Arc::new(GitStatusTask {
        nodes: Mutex::new(Vec::new()),
        done: AtomicBool::new(false),
        cancelled: AtomicBool::new(false),
    });
    let task_clone = Arc::clone(&task);

    thread::spawn(move || {
        let nodes = perf().time("git panel scan", || {
            compute_git_nodes(&params, &|| task_clone.is_cancelled())
        });
        if !task_clone.is_cancelled() {
            if let Ok(mut v) = task_clone.nodes.lock() {
                *v = nodes;
            }
            task_clone.done.store(true, Ordering::Relaxed);
            waker.wake();
        }
    });

    task
}
