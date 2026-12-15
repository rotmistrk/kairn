//! `TypedKey` — the character a key in insert mode is about to type or
//! delete, kept until the edit it makes is reported (hook events).

use txv_core::prelude::{KeyCode, KeyEvent};
use txv_edit::editor::keymap::EditorMode;

use crate::editor::Editor;

/// What the last key does to the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypedKey {
    Inserted(char),
    Deleted(char),
}

impl TypedKey {
    /// The key's effect, when it types or deletes one character in insert
    /// or replace mode (before the key runs, so a deleted one is known).
    pub(crate) fn of(key: &KeyEvent, editor: &Editor) -> Option<Self> {
        if !matches!(editor.mode(), EditorMode::Insert | EditorMode::Replace) {
            return None;
        }
        let mods = key.modifiers();
        if mods.ctrl() || mods.alt() {
            return None;
        }
        match key.code() {
            KeyCode::Char(c) => Some(Self::Inserted(c)),
            KeyCode::Enter => Some(Self::Inserted('\n')),
            KeyCode::Tab => Some(Self::Inserted('\t')),
            KeyCode::Backspace => before_cursor(editor).map(Self::Deleted),
            KeyCode::Delete => at_cursor(editor).map(Self::Deleted),
            _ => None,
        }
    }
}

/// The character left of the cursor ('\n' at a line start, joining lines).
fn before_cursor(editor: &Editor) -> Option<char> {
    let (line, col) = (editor.cursor_line(), editor.cursor_col());
    if col == 0 {
        return (line > 0).then_some('\n');
    }
    let text = editor.buf().line(line)?;
    text.chars().nth(col - 1)
}

/// The character under the cursor ('\n' at a line end).
fn at_cursor(editor: &Editor) -> Option<char> {
    let text = editor.buf().line(editor.cursor_line())?;
    Some(text.chars().nth(editor.cursor_col()).unwrap_or('\n'))
}
