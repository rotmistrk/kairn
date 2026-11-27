//! Deferred action processing: diff, revert, save, force close.

use std::fs::metadata;
use std::path::PathBuf;

use txv_core::message::Message;

use super::delegate::KairnDelegate;
use crate::commands::{CM_DIFF_OPEN_VIEW, CM_FS_CHANGED, CM_TAB_CLOSE};
use crate::editor::Editor;
use crate::views::editor::diff_model::{is_change, DiffState};

use super::hunk_ops::revert_hunk_at;

impl KairnDelegate {
    pub(crate) fn process_deferred(&mut self, editor: &mut Editor) {
        self.flush_force_close(editor);
        self.flush_diff(editor);
        self.flush_revert(editor);
        self.flush_nodiff(editor);
        self.flush_save(editor);
    }

    fn flush_force_close(&mut self, editor: &mut Editor) {
        if !self.force_close {
            return;
        }
        self.force_close = false;
        editor.buf().mark_saved();
        // CM_TAB_CLOSE removes the tab and reports it (CM_FILE_CLOSED) once.
        self.emit(CM_TAB_CLOSE, None);
    }

    fn flush_diff(&mut self, editor: &mut Editor) {
        if self.pending_diff.is_none() {
            return;
        }
        let args = self.pending_diff.take().unwrap_or_default();
        use crate::diff::git_file_content;
        use crate::views::editor::diff_model::{build_diff_lines, parse_diff_args};
        let opts = parse_diff_args(&args);
        let rel = self
            .path
            .strip_prefix(&self.root_dir)
            .unwrap_or(&self.path)
            .to_string_lossy()
            .to_string();
        let base_content = git_file_content(&self.root_dir, &rel, &opts.base).unwrap_or_default();
        let current = editor.buf().content();
        let lines = build_diff_lines(&base_content, &current, &opts);
        let has_changes = lines.iter().any(is_change);
        let base_ref = opts.base.clone();
        if !has_changes {
            editor.set_status(format!("[no changes vs {}]", base_ref));
            self.dirty = true;
            return;
        }
        let ds = DiffState::new(lines, 0, base_ref, opts.context, opts.ignore_ws);
        self.diff_state = Some(ds.clone());
        let path = self.path.clone();
        let data: (DiffState, String, PathBuf, bool, bool, String) =
            (ds, current, path, self.settings.number, opts.side_by_side, base_content);
        self.emit(CM_DIFF_OPEN_VIEW, Some(Box::new(data)));
    }

    fn flush_revert(&mut self, editor: &mut Editor) {
        if !self.pending_revert {
            return;
        }
        self.pending_revert = false;
        let Some(ds) = &self.diff_state else {
            return;
        };
        match revert_hunk_at(editor, ds) {
            Ok(_) => {
                self.diff_state = None;
                self.dirty = true;
            }
            Err(e) => log::warn!("revert hunk in {}: {e}", self.path.display()),
        }
    }

    fn flush_nodiff(&mut self, editor: &mut Editor) {
        if !self.pending_nodiff {
            return;
        }
        self.pending_nodiff = false;
        editor.set_status(String::new());
    }

    fn flush_save(&mut self, editor: &mut Editor) {
        if !self.save_requested {
            return;
        }
        self.save_requested = false;
        let content = editor.buf().content();
        if self.store.save(&content).is_ok() {
            editor.buf().mark_saved();
            self.disk_mtime = metadata(&self.path).and_then(|m| m.modified()).ok();
            self.emit_broadcast(CM_FS_CHANGED, None);
            let name = self.path.file_name().unwrap_or_default().to_string_lossy().to_string();
            let msg = Message::info("editor", format!("Saved: {name}"));
            self.emit(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
            self.refresh_gutter_signs_from(editor);
        }
    }
}
