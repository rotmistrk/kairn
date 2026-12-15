//! What the user is looking at, for Kiro's prompt (`kiro.context on`).

use std::path::PathBuf;

use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::handler::AppState;
use crate::slots::SlotId;
use crate::views::editor::EditorView;

/// Longest context text handed to Kiro.
const MAX_CHARS: usize = 600;

/// What the active editor of the center panel shows: (absolute path, cursor,
/// selected lines), 1-based.
type EditorPlace = (PathBuf, (usize, usize), Option<(usize, usize)>);

fn active_editor(desktop: &mut TiledWorkspace) -> Option<EditorPlace> {
    let panel = desktop.panel_mut(SlotId::Center as usize)?;
    let view = panel.active_view_mut()?;
    let any = view.as_any_mut()?;
    let editor = any.downcast_ref::<EditorView>()?;
    let ed = editor.editor();
    let cursor = (ed.cursor_line() + 1, ed.cursor_col() + 1);
    let selection = ed.visual_range().map(|(start, end)| {
        let (from, _) = ed.buf().offset_to_line_col(start);
        let (to, _) = ed.buf().offset_to_line_col(end);
        (from + 1, to + 1)
    });
    Some((editor.path().to_path_buf(), cursor, selection))
}

/// One line about the active editor: file (relative to the root), cursor,
/// selection, git branch. `None` when no editor is active.
pub fn prompt_context(desktop: &mut TiledWorkspace, state: &mut AppState) -> Option<String> {
    let (abs, cursor, selection) = active_editor(desktop)?;
    let rel = abs.strip_prefix(state.root_dir()).unwrap_or(&abs).display().to_string();
    let branch = state.ui_mut().branch_cache_mut().branch_for(&abs).to_string();
    Some(describe(&rel, Some(cursor), selection, &branch))
}

/// `[kairn] The user has src/main.rs open (line 12, col 4; lines 10-14 selected); git branch main.`
pub fn describe(file: &str, cursor: Option<(usize, usize)>, selection: Option<(usize, usize)>, branch: &str) -> String {
    let mut place = Vec::new();
    if let Some((line, col)) = cursor {
        place.push(format!("line {line}, col {col}"));
    }
    if let Some((from, to)) = selection {
        place.push(format!("lines {from}-{to} selected"));
    }
    let mut text = format!("[kairn] The user has {file} open");
    if !place.is_empty() {
        text.push_str(&format!(" ({})", place.join("; ")));
    }
    if !branch.is_empty() {
        text.push_str(&format!("; git branch {branch}"));
    }
    text.push('.');
    text.chars().take(MAX_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::describe;

    #[test]
    fn file_cursor_selection_and_branch() {
        assert_eq!(
            describe("src/main.rs", Some((12, 4)), Some((10, 14)), "main"),
            "[kairn] The user has src/main.rs open (line 12, col 4; lines 10-14 selected); git branch main."
        );
    }

    #[test]
    fn what_is_unknown_is_left_out_and_the_text_is_capped() {
        assert_eq!(describe("a.rs", None, None, ""), "[kairn] The user has a.rs open.");
        assert_eq!(describe(&"x".repeat(900), None, None, "").chars().count(), 600);
    }
}
