//! The editor tells the key context which binding classes are active: the
//! class of its mode while it has the focus.

use txv_edit::editor::key_source::EditorKeyClass;
use txv_edit::editor::keymap::EditorMode;

use super::delegate::KairnDelegate;

/// The binding class of an editor mode (None: the command line has keys).
fn class_of(mode: EditorMode) -> Option<&'static str> {
    match mode {
        EditorMode::Normal => Some(EditorKeyClass::Normal.name()),
        EditorMode::Insert | EditorMode::Replace => Some(EditorKeyClass::Insert.name()),
        EditorMode::Visual | EditorMode::VisualLine | EditorMode::VisualBlock => Some(EditorKeyClass::Visual.name()),
        EditorMode::Command | EditorMode::Search => None,
    }
}

impl KairnDelegate {
    /// Focused, or the mode changed while focused: publish the mode's class.
    pub(super) fn publish_key_classes(&mut self, mode: EditorMode) {
        let classes: Vec<&str> = class_of(mode).into_iter().collect();
        self.bindings.context_mut(|c| c.set_view_classes(&classes));
        self.keys_published = true;
    }

    /// Focus lost: the editor's classes are no longer active.
    pub(super) fn withdraw_key_classes(&mut self, mode: EditorMode) {
        let classes: Vec<&str> = class_of(mode).into_iter().collect();
        self.bindings.context_mut(|c| c.clear_view_classes(&classes));
        self.keys_published = false;
    }

    /// The mode changed: publish only while this editor has the focus.
    pub(super) fn mode_key_classes(&mut self, mode: EditorMode) {
        if self.keys_published {
            self.publish_key_classes(mode);
        }
    }
}
