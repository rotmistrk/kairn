//! GitChangesView — non-closeable tab showing changed files grouped by status.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use txv_core::prelude::*;
use txv_core::run::Waker;
use txv_widgets::tree_view::TreeData;
use txv_widgets::TreeView;

use crate::commands::*;
use crate::git_status_async::{git_status_async, GitStatusTask};
use crate::git_status_params::GitStatusParams;
use crate::git_watcher::WatchHandle;
use crate::keymap::{ClassKeys, KeyDispatch, SharedBindings};
use crate::perf::global as perf;
use crate::scan::effective::Effective;
use crate::scan::limits::ScanLimits;
use txv_core::keymap::KeyBound;

pub use self::data::GitChangesData;
pub(crate) mod builders;
pub(crate) mod change_node;
mod data;
mod handle;
mod key_actions;

/// The git changes view — wraps TreeView<GitChangesData>.
pub struct GitChangesView {
    inner: TreeView<GitChangesData>,
    watcher: Option<WatchHandle>,
    root: PathBuf,
    roots: Vec<PathBuf>,
    last_key_was_right: bool,
    /// The live `git` key bindings.
    keys: ClassKeys,
    needs_rebuild: bool,
    /// How often to rescan without a watcher's word (`poll`; off: never).
    poll_every: Option<Duration>,
    /// When the last rescan started.
    last_scan: Option<Instant>,
    /// Cooldown ticks after rebuild to avoid feedback loop (status read triggers watcher).
    cooldown: u16,
    /// Git diff base commits per root.
    diff_base: HashMap<PathBuf, String>,
    /// Dynamic title.
    display_title: String,
    /// In-flight async git status task.
    task: Option<Arc<GitStatusTask>>,
    /// Waker for async notification.
    waker: Waker,
}

impl GitChangesView {
    pub fn new(root: PathBuf, watcher: Option<WatchHandle>, bindings: SharedBindings) -> Self {
        let data = GitChangesData::new(&root);
        Self {
            inner: TreeView::new(data),
            watcher,
            roots: vec![root.clone()],
            root,
            last_key_was_right: false,
            keys: ClassKeys::new(Self::binding_class(), bindings),
            needs_rebuild: true,
            poll_every: Effective::default().poll(),
            last_scan: None,
            cooldown: 0,
            diff_base: HashMap::new(),
            display_title: "Git".to_string(),
            task: None,
            waker: Waker::noop(),
        }
    }

    /// Create with multiple workspace roots.
    pub fn with_roots(roots: Vec<PathBuf>, watcher: Option<WatchHandle>, bindings: SharedBindings) -> Self {
        let primary = roots.first().cloned().unwrap_or_default();
        let data = GitChangesData::new(&primary);
        Self {
            inner: TreeView::new(data),
            watcher,
            root: primary,
            roots,
            last_key_was_right: false,
            keys: ClassKeys::new(Self::binding_class(), bindings),
            needs_rebuild: true,
            poll_every: Effective::default().poll(),
            last_scan: None,
            cooldown: 0,
            diff_base: HashMap::new(),
            display_title: "Git".to_string(),
            task: None,
            waker: Waker::noop(),
        }
    }

    /// Use the config's scan limits, starting with a new scan.
    pub fn set_scan_limits(&mut self, limits: ScanLimits) {
        self.poll_every = limits.for_root(&self.root).poll();
        self.inner.data_mut().set_limits(limits);
        self.needs_rebuild = true;
    }

    /// Set the waker for async notifications.
    pub fn set_waker(&mut self, waker: Waker) {
        self.waker = waker;
    }

    /// Absolute path of the selected file (git operations find its repository).
    fn selected_path(&mut self) -> Option<String> {
        let row = self.inner.cursor();
        let id = self.inner.data_mut().visible_id(row);
        let abs = self.inner.data_mut().file_path(id)?;
        Some(abs.to_string_lossy().to_string())
    }
}

impl View for GitChangesView {
    delegate_view!(inner, override { title, handle, cursor, select, unselect });

    fn select(&mut self) {
        self.inner.select();
        self.keys.focused();
    }

    fn unselect(&mut self) {
        self.inner.unselect();
        self.keys.unfocused();
    }

    fn title(&self) -> &str {
        &self.display_title
    }

    fn cursor(&self) -> Option<CursorRequest> {
        None
    }

    fn can_close(&self) -> CloseResult {
        CloseResult::Denied("permanent tab".to_string())
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        if let Event::Tick = event {
            let _t = perf().timer("git panel tick");
            return self.handle_tick();
        }
        if let Event::Command {
            id,
            data,
            broadcast: true,
        } = event
        {
            if *id == CM_ROOTS_CHANGED {
                if let Some(rcd) = data.as_ref().and_then(|d| d.downcast_ref::<RootsChangedData>()) {
                    self.roots = rcd.paths.clone();
                    self.inner.data_mut().set_root_badge_colors(rcd.colors.clone());
                    self.inner.data_mut().set_root_labels(rcd.labels.clone());
                    self.needs_rebuild = true;
                }
                return HandleResult::Ignored;
            }
            if *id == CM_SCAN_CHANGED {
                let limits = self.inner.data_mut().limits().clone();
                self.set_scan_limits(limits);
                return HandleResult::Ignored;
            }
            if *id == CM_GIT_BASE_CHANGED {
                self.apply_diff_base(data);
                return HandleResult::Consumed;
            }
        }
        if let Event::Command { id, data, .. } = event {
            if *id == CM_OK {
                return self.handle_cm_ok(data);
            }
        }
        if let Event::Key(key) = event {
            return self.dispatch_key(*key);
        }
        HandleResult::Ignored
    }
}

impl GitChangesView {
    fn apply_diff_base(&mut self, data: &Option<Box<dyn std::any::Any + Send>>) {
        let new_base = data
            .as_ref()
            .and_then(|d| d.downcast_ref::<HashMap<PathBuf, String>>())
            .cloned()
            .unwrap_or_default();
        self.diff_base = new_base;
        self.display_title = format_git_title(&self.diff_base);
        self.inner.data_mut().set_diff_base(self.diff_base.clone());
        self.needs_rebuild = true;
    }

    fn handle_tick(&mut self) -> HandleResult {
        // Check if async task completed
        if let Some(task) = &self.task {
            if task.is_done() {
                let nodes = task.take_nodes();
                self.task = None;
                self.inner.data_mut().apply_nodes(nodes);
                self.inner.mark_dirty();
                self.cooldown = 4;
                return HandleResult::Ignored;
            }
        }
        if self.cooldown > 0 {
            self.cooldown -= 1;
            if self.cooldown == 0 {
                if let Some(w) = self.watcher.as_mut() {
                    w.has_changes();
                }
            }
            return HandleResult::Ignored;
        }
        let poll = self
            .poll_every
            .is_some_and(|every| self.last_scan.is_none_or(|t| t.elapsed() >= every));
        let changed = self.needs_rebuild || poll || self.watcher.as_mut().is_some_and(|w| w.has_changes());
        if changed && self.task.is_none() {
            self.needs_rebuild = false;
            self.spawn_rebuild();
        }
        HandleResult::Ignored
    }

    fn spawn_rebuild(&mut self) {
        if let Some(old) = self.task.take() {
            old.cancel();
        }
        self.last_scan = Some(Instant::now());
        let collapsed = self.inner.data_mut().collapsed_keys();
        let params = GitStatusParams {
            roots: self.roots.clone(),
            diff_base: self.diff_base.clone(),
            root_badge_colors: self.inner.data_mut().badge_colors().to_vec(),
            root_labels: self.inner.data_mut().labels().to_vec(),
            collapsed,
            limits: self.inner.data_mut().limits().clone(),
        };
        self.task = Some(git_status_async(params, self.waker.clone()));
    }
}

fn format_git_title(_base: &HashMap<PathBuf, String>) -> String {
    "Git".to_string()
}
