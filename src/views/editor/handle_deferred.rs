//! Deferred action processing: diff, revert, save, force close.

use std::path::PathBuf;

use txv_core::message::Message;

use super::delegate::KairnDelegate;
use crate::commands::{CM_DIFF_OPEN_VIEW, CM_SAVE_REQUEST, CM_TAB_CLOSE};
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
        let (opts, base_content, lines) = self.diff_against_base(editor, &args);
        let current = editor.buf().content();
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

    /// `:w`: a file asks the app to save (it runs the pre-save hooks first,
    /// then writes through `EditorViewExt::save` and runs file-save); other
    /// content (a todo note) is handed to its store here.
    fn flush_save(&mut self, editor: &mut Editor) {
        if !self.save_requested {
            return;
        }
        self.save_requested = false;
        if self.store.is_file() {
            self.emit(CM_SAVE_REQUEST, Some(Box::new(self.path.clone())));
            return;
        }
        self.save_to_store(editor);
    }

    fn save_to_store(&mut self, editor: &mut Editor) {
        let content = editor.buf().content();
        match self.store.save(&content) {
            Ok(()) => {
                editor.buf().mark_saved();
                let name = self.path.file_name().unwrap_or_default().to_string_lossy().to_string();
                let msg = Message::info("editor", format!("Saved: {name}"));
                self.emit(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
            }
            Err(e) => {
                let msg = Message::error("editor", format!("Save failed: {e}"));
                self.emit(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
            }
        }
    }
}
