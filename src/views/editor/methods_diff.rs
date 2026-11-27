//! EditorView diff mode methods via extension trait.

use txv_core::message::Message;

use super::hunk_ops::revert_hunk_at;
use super::EditorView;

pub trait EditorViewDiffExt {
    fn toggle_diff(&mut self, args: &str);
    fn set_diff_state(&mut self, state: super::diff_model::DiffState);
    fn set_sbs_state(&mut self, state: super::sbs_model::SbsDiffState);
    fn revert_hunk(&mut self) -> Result<String, String>;
    fn flush_pending(&mut self);
}

impl EditorViewDiffExt for EditorView {
    fn toggle_diff(&mut self, args: &str) {
        self.delegate_mut().set_pending_diff(args.to_string());
    }

    fn set_diff_state(&mut self, state: super::diff_model::DiffState) {
        *self.delegate_mut().diff_state_mut() = Some(state);
        let status = self.editor().status().to_string();
        if !status.is_empty() {
            let msg = Message::info("editor", status);
            self.put_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
        }
        self.mark_dirty();
    }

    fn set_sbs_state(&mut self, _state: super::sbs_model::SbsDiffState) {}

    fn revert_hunk(&mut self) -> Result<String, String> {
        let (delegate, editor) = self.delegate_and_editor_mut();
        let ds = delegate.diff_state_ref().as_ref().ok_or("Not in diff mode")?;
        let msg = revert_hunk_at(editor, ds)?;
        *delegate.diff_state_mut() = None;
        self.mark_dirty();
        Ok(msg)
    }

    /// Run the delegate's deferred actions now instead of on the next tick.
    /// Same code path as the tick: `KairnDelegate::process_deferred`.
    fn flush_pending(&mut self) {
        let (delegate, editor) = self.delegate_and_editor_mut();
        delegate.sync_settings(editor);
        delegate.process_deferred(editor);
        if delegate.is_dirty() {
            delegate.set_dirty(false);
            self.mark_dirty();
        }
    }
}
