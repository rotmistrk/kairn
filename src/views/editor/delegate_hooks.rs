//! Hook events the editor sees: a character typed or deleted, a word
//! finished, the mode changed, the selection changed, text pasted. Each
//! goes to the app as CM_HOOK_EVENT (`hook add` scripts run there).

use txv_edit::editor::keymap::EditorMode;
use txv_edit::editor::EditorAction;

use super::delegate::KairnDelegate;
use super::typed_key::TypedKey;
use crate::commands::{HookFire, CM_HOOK_EVENT};
use crate::editor::Editor;
use crate::scripting::hooks::HookEvent;

impl KairnDelegate {
    pub(super) fn hook(&mut self, event: HookEvent, text: impl Into<String>) {
        self.emit(CM_HOOK_EVENT, Some(Box::new(HookFire::new(event, text))));
    }

    /// After a key: when it changed the text, the character it typed or
    /// deleted (and a word it finished) are hook events.
    pub(super) fn typing_hooks(&mut self, action: &EditorAction, editor: &Editor) {
        let Some(typed) = self.typed.take() else {
            return;
        };
        if *action != EditorAction::ContentChanged {
            return;
        }
        match typed {
            TypedKey::Deleted(c) => self.hook(HookEvent::CharDeleted, c),
            TypedKey::Inserted(c) => {
                self.hook(HookEvent::CharInserted, c);
                if let Some(word) = finished_word(editor, c) {
                    self.hook(HookEvent::WordCompleted, word);
                }
            }
        }
    }

    /// The mode changed (filter text: the new mode); entering or leaving a
    /// visual mode also changes the selection.
    pub(super) fn mode_hooks(&mut self, old: EditorMode, new: EditorMode) {
        self.hook(HookEvent::ModeChanged, mode_name(new));
        if is_visual(old) || is_visual(new) {
            self.selection_hook(new);
        }
    }

    /// The cursor moved: in a visual mode that changes the selection.
    pub(super) fn cursor_hooks(&mut self, editor: &Editor) {
        if is_visual(editor.mode()) {
            self.selection_hook(editor.mode());
        }
    }

    /// Filter text: the selection's mode, "" when there is no selection.
    fn selection_hook(&mut self, mode: EditorMode) {
        let text = if is_visual(mode) {
            mode_name(mode)
        } else {
            ""
        };
        self.hook(HookEvent::SelectionChanged, text);
    }
}

/// The name of a mode, as `mode-changed` filters see it.
pub(crate) fn mode_name(mode: EditorMode) -> &'static str {
    match mode {
        EditorMode::Normal => "normal",
        EditorMode::Insert => "insert",
        EditorMode::Replace => "replace",
        EditorMode::Visual => "visual",
        EditorMode::VisualLine => "visual-line",
        EditorMode::VisualBlock => "visual-block",
        EditorMode::Command => "command",
        EditorMode::Search => "search",
    }
}

fn is_visual(mode: EditorMode) -> bool {
    matches!(
        mode,
        EditorMode::Visual | EditorMode::VisualLine | EditorMode::VisualBlock
    )
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The word `c` (just typed, left of the cursor) ends, if `c` is not part
/// of a word itself: "todo" after typing "todo ".
fn finished_word(editor: &Editor, c: char) -> Option<String> {
    if is_word_char(c) {
        return None;
    }
    let (line, end) = if c == '\n' {
        let prev = editor.cursor_line().checked_sub(1)?;
        let text = editor.buf().line(prev)?;
        let len = text.chars().count();
        (text, len)
    } else {
        let text = editor.buf().line(editor.cursor_line())?;
        (text, editor.cursor_col().checked_sub(1)?)
    };
    let before: Vec<char> = line.chars().take(end).collect();
    let start = before.iter().rposition(|ch| !is_word_char(*ch)).map_or(0, |i| i + 1);
    let word_chars = before.get(start..)?;
    let word: String = word_chars.iter().collect();
    (!word.is_empty()).then_some(word)
}
