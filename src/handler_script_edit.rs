//! Script-triggered editor mutations: replace-selection, delete-line, replace-word.

use txv_core::program::CommandContext;

use crate::app_state::AppState;
use crate::editor::command::Command;
use crate::editor::keymap::EditorMode;
use crate::handler::with_active_editor;

/// Handle CM_EDITOR_REPLACE_SELECTION — replace visual selection with text.
pub fn handle_replace_selection(ctx: &mut CommandContext, _state: &AppState) {
    let text = {
        let Some(t) = ctx.data().as_ref().and_then(|d| d.downcast_ref::<String>()) else {
            return;
        };
        t.clone()
    };
    with_active_editor(ctx, |editor| {
        if let Some((start, end)) = editor.editor().visual_range() {
            editor.editor().buf().delete(start, end);
            editor.editor().buf().insert(start, &text);
            let (l, c) = editor.editor().buf().offset_to_line_col(start + text.len());
            editor.editor_mut().set_cursor_line(l);
            editor.editor_mut().set_cursor_col(c);
            editor.editor_mut().set_mode(EditorMode::Normal);
            editor.editor_mut().set_visual_anchor(None);
        }
    });
}

/// Handle CM_EDITOR_DELETE_LINE — delete a specific line.
pub fn handle_delete_line(ctx: &mut CommandContext, _state: &AppState) {
    let line = ctx
        .data()
        .as_ref()
        .and_then(|d| d.downcast_ref::<Option<u32>>())
        .copied()
        .flatten();
    with_active_editor(ctx, |editor| {
        let target = line
            .map(|n| n.saturating_sub(1) as usize)
            .unwrap_or(editor.editor().cursor_line());
        let start = editor.editor().buf().line_col_to_offset(target, 0);
        let end = if target + 1 < editor.editor().buf().line_count() {
            editor.editor().buf().line_col_to_offset(target + 1, 0)
        } else {
            Some(editor.editor().buf().len())
        };
        if let (Some(s), Some(e)) = (start, end) {
            if e > s {
                editor.editor().buf().delete(s, e);
                editor.editor_mut().clamp_cursor();
            }
        }
    });
}

/// Handle CM_EDITOR_REPLACE_WORD — replace word under cursor.
pub fn handle_replace_word(ctx: &mut CommandContext, _state: &AppState) {
    let text = {
        let Some(t) = ctx.data().as_ref().and_then(|d| d.downcast_ref::<String>()) else {
            return;
        };
        t.clone()
    };
    with_active_editor(ctx, |editor| {
        let line_content = editor
            .editor()
            .buf()
            .line(editor.editor().cursor_line())
            .unwrap_or_default();
        let col = editor.editor().cursor_col();
        let Some((start, end)) = word_bounds_at(&line_content, col) else {
            return;
        };
        let cursor_line = editor.editor().cursor_line();
        let line_start = editor.editor().buf().line_col_to_offset(cursor_line, start);
        let line_end = editor.editor().buf().line_col_to_offset(cursor_line, end);
        if let (Some(s), Some(e)) = (line_start, line_end) {
            editor.editor().buf().delete(s, e);
            editor.editor().buf().insert(s, &text);
            // On the word: after the new text; past it (word-completed):
            // where it was, moved by the change in length.
            let new_col = if col >= end {
                col + text.chars().count() - (end - start)
            } else {
                start + text.chars().count()
            };
            editor.editor_mut().set_cursor_col(new_col);
        }
    });
}

/// The word under the cursor; else the word ending at the cursor, or one
/// character before it (just after a word was finished by a space or a
/// punctuation mark: the `word-completed` hook).
fn word_bounds_at(line: &str, col: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let on_word = |i: usize| chars.get(i).is_some_and(|c| is_word(*c));
    let at = if on_word(col) {
        col
    } else if col >= 1 && on_word(col - 1) {
        col - 1
    } else if col >= 2 && on_word(col - 2) {
        col - 2
    } else {
        return None;
    };
    let start = at - (0..at).rev().take_while(|&i| on_word(i)).count();
    let end = at + (at..chars.len()).take_while(|&i| on_word(i)).count();
    Some((start, end))
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Handle CM_EDITOR_SEARCH — set search pattern and highlight matches.
pub fn handle_search(ctx: &mut CommandContext, _state: &AppState, pattern: &str) {
    let pat = pattern.to_string();
    with_active_editor(ctx, |editor| {
        editor.editor_mut().set_search_pattern(pat);
        editor.editor_mut().update_highlight();
    });
}

/// Handle CM_EDITOR_CLEAR_HIGHLIGHT — clear search highlights.
pub fn handle_clear_highlight(ctx: &mut CommandContext, _state: &AppState) {
    with_active_editor(ctx, |editor| {
        editor.editor_mut().set_highlight(None);
    });
}

pub fn handle_editor_set(ctx: &mut CommandContext, option: &str) {
    let cmd = format!("set {option}");
    with_active_editor(ctx, |editor| {
        editor.editor_mut().execute(Command::ExCommand(cmd));
    });
}
