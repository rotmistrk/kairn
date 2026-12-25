//! FileTreeView — wraps TreeView<FileTreeData>, emits CM_OPEN_FILE on Enter.

#[path = "tree_dired.rs"]
mod tree_dired;
#[path = "tree_keys.rs"]
mod tree_keys;

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use txv_core::cell::Color;
use txv_core::cursor::{CursorRequest, CursorShape};
use txv_core::prelude::*;
use txv_widgets::{FileTreeData, TreeView};

use crate::app_palette::app_palette;
use crate::commands::{RootsChangedData, CM_FS_CHANGED, CM_OPEN_FILES_CHANGED, CM_ROOTS_CHANGED, CM_SCAN_CHANGED};

use crate::git_status::FileStatus;
use crate::git_watcher::WatchHandle;
use crate::keymap::{ClassKeys, KeyDispatch, SharedBindings};
use crate::perf::global as perf;
use crate::scan::effective::Effective;
use crate::scan::limits::ScanLimits;
use crate::views::tree_colors::ColorJob;
use crate::views::tree_scan_policy::ScanTreePolicy;
use txv_core::keymap::KeyBound;

pub struct FileTreeView {
    pub(crate) inner: TreeView<FileTreeData>,
    pub(super) last_key_was_right: bool,
    pub(super) watcher: Option<WatchHandle>,
    pub(super) root: PathBuf,
    pub(super) refresh_counter: u16,
    pub(super) filter_active: bool,
    pub(super) marked: HashSet<PathBuf>,
    colors: ColorJob,
    /// What the colour scans may cover (the `scan` command's settings).
    limits: ScanLimits,
    /// How often to scan for colours without a watcher's word (`poll`; off: never).
    poll_every: Option<Duration>,
    /// The live `tree` key bindings.
    pub(super) keys: ClassKeys,
}

impl FileTreeView {
    /// `bindings`: the application's key bindings (class `tree`).
    pub fn new(root: PathBuf, watcher: Option<WatchHandle>, bindings: SharedBindings) -> Self {
        let data = FileTreeData::new(root.clone());
        let mut view = Self {
            inner: TreeView::new(data),
            last_key_was_right: false,
            watcher,
            root,
            refresh_counter: 0,
            filter_active: false,
            marked: HashSet::new(),
            colors: ColorJob::new(),
            limits: ScanLimits::default(),
            poll_every: Effective::default().poll(),
            keys: ClassKeys::new(Self::binding_class(), bindings),
        };
        view.request_colors();
        view
    }

    /// List entries and scan for colours within the config's scan limits:
    /// ignored entries are skipped, hidden ones left out (reloads the tree).
    pub fn set_scan_limits(&mut self, limits: ScanLimits) {
        let policy = ScanTreePolicy::new(limits.clone());
        self.poll_every = limits.for_root(&self.root).poll();
        self.limits = limits;
        self.inner.data_mut().set_entry_policy(Some(Box::new(policy)));
        self.inner.mark_dirty();
        self.request_colors();
    }

    pub fn set_show_icons(&mut self, on: bool) {
        self.inner.data_mut().set_show_icons(on);
    }

    /// Create a multi-root file tree view.
    pub fn with_roots(roots: Vec<PathBuf>, watcher: Option<WatchHandle>, bindings: SharedBindings) -> Self {
        let primary = roots.first().cloned().unwrap_or_default();
        let data = FileTreeData::with_roots(roots);
        let mut view = Self {
            inner: TreeView::new(data),
            last_key_was_right: false,
            watcher,
            root: primary,
            refresh_counter: 0,
            filter_active: false,
            marked: HashSet::new(),
            colors: ColorJob::new(),
            limits: ScanLimits::default(),
            poll_every: Effective::default().poll(),
            keys: ClassKeys::new(Self::binding_class(), bindings),
        };
        view.request_colors();
        view
    }

    /// Scan git status for the colours in the background (one scan at a time).
    pub(super) fn request_colors(&mut self) {
        let roots = self.color_roots();
        self.colors.request(roots, self.limits.clone(), status_color);
    }

    /// The periodic form of [`request_colors`](Self::request_colors): at most
    /// once per the root's `poll` interval, never when it is off.
    pub(super) fn poll_colors(&mut self) {
        let Some(every) = self.poll_every else {
            return;
        };
        if !self.colors.poll_due(every) {
            return;
        }
        let roots = self.color_roots();
        self.colors
            .request_polled(roots, self.limits.clone(), status_color, every);
    }

    fn color_roots(&mut self) -> Vec<PathBuf> {
        self.inner
            .data_mut()
            .all_roots()
            .iter()
            .map(|p| p.to_path_buf())
            .collect()
    }

    /// Apply the colours of a finished scan, and start the scan a request
    /// kept while it ran.
    pub(super) fn apply_pending_colors(&mut self) -> bool {
        let applied = match self.colors.take() {
            Some(c) => {
                self.inner.data_mut().set_colors(c);
                self.inner.mark_dirty();
                true
            }
            None => false,
        };
        if self.colors.rerun_due() {
            self.request_colors();
        }
        applied
    }

    /// Signal that a save occurred (immediate refresh trigger).
    pub fn notify_save(&self) {
        if let Some(w) = &self.watcher {
            w.signal_change();
        }
    }

    pub(super) fn clear_filter(&mut self) {
        if self.filter_active {
            self.filter_active = false;
            self.inner.data_mut().set_filter("");
            self.inner.mark_dirty();
        }
    }

    /// Return paths of all expanded directories.
    pub fn expanded_paths(&mut self) -> Vec<PathBuf> {
        self.inner.data_mut().expanded_paths()
    }

    /// Expand directories matching the given paths.
    pub fn expand_paths(&mut self, paths: &[PathBuf]) {
        self.inner.data_mut().expand_paths(paths);
    }
}

fn status_color(status: FileStatus) -> Color {
    let app = app_palette();
    match status {
        FileStatus::Modified => app.git().modified().fg(),
        FileStatus::Added => app.git().added().fg(),
        FileStatus::Untracked => app.git().untracked().fg(),
        FileStatus::Ignored => app.git().ignored().fg(),
        FileStatus::Conflict => app.git().conflict().fg(),
        FileStatus::Clean => Color::Reset,
    }
}

impl View for FileTreeView {
    delegate_view!(inner, override { title, handle, select, unselect, can_close, cursor });

    fn title(&self) -> &str {
        "Files"
    }

    fn can_close(&self) -> CloseResult {
        CloseResult::Denied("permanent tab".to_string())
    }

    fn cursor(&self) -> Option<txv_core::cursor::CursorRequest> {
        if !self.filter_active {
            return None;
        }
        Some(CursorRequest::new(
            1 + self.inner.data().filter().len() as u16,
            self.inner.bounds().h().saturating_sub(1),
            CursorShape::Bar,
        ))
    }

    fn unselect(&mut self) {
        self.clear_filter();
        self.inner.unselect();
        self.keys.unfocused();
    }

    fn select(&mut self) {
        self.inner.select();
        self.keys.focused();
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        if let Event::Tick = event {
            let _t = perf().timer("file tree tick");
            return self.handle_tick();
        }
        if let Event::Command {
            id,
            data,
            broadcast: true,
        } = event
        {
            return self.handle_broadcast(*id, data);
        }
        if let Event::Key(key) = event {
            if let Some(result) = self.handle_filter_key(key) {
                return result;
            }
            return self.dispatch_key(*key);
        }
        if let Event::Command { id: CM_OK, data, .. } = event {
            return self.handle_cm_ok(data);
        }
        self.inner.handle(event)
    }
}

impl FileTreeView {
    fn handle_broadcast(&mut self, id: u16, data: &Option<Box<dyn std::any::Any + Send>>) -> HandleResult {
        if id == CM_FS_CHANGED {
            return self.handle_save();
        }
        if id == CM_ROOTS_CHANGED {
            if let Some(rcd) = data.as_ref().and_then(|d| d.downcast_ref::<RootsChangedData>()) {
                self.inner.data_mut().set_roots(rcd.paths.clone());
                self.inner.data_mut().set_root_labels(&rcd.labels);
                self.inner.data_mut().set_root_badge_colors(rcd.colors.clone());
                self.inner.mark_dirty();
                self.request_colors();
            }
            return HandleResult::Ignored;
        }
        if id == CM_SCAN_CHANGED {
            self.set_scan_limits(self.limits.clone());
            return HandleResult::Ignored;
        }
        if id == CM_OPEN_FILES_CHANGED {
            if let Some(set) = data.as_ref().and_then(|d| d.downcast_ref::<HashSet<PathBuf>>()) {
                self.inner.data_mut().set_open_files(set.clone());
                self.inner.mark_dirty();
            }
            return HandleResult::Ignored;
        }
        HandleResult::Ignored
    }
}
