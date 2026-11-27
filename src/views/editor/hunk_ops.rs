//! Diff hunk revert: find the hunk under the diff cursor and undo it in the buffer.
//!
//! The single implementation behind the deferred `:revert` (KairnDelegate)
//! and `EditorView::revert_hunk` (MCP, DiffView).

use crate::editor::Editor;
use crate::views::editor::diff_model::{is_change, DiffLine, DiffState};

/// Revert the hunk under the diff cursor in `ds`.
pub(crate) fn revert_hunk_at(editor: &mut Editor, ds: &DiffState) -> Result<String, String> {
    let cursor = ds.cursor;
    if cursor >= ds.lines.len() {
        return Err("Cursor out of range".to_string());
    }
    if !is_change(&ds.lines[cursor]) {
        return Err("Cursor not on a change".to_string());
    }
    let (start, end) = hunk_bounds(&ds.lines, cursor);
    let (buf_lines, deleted_text, insert_line) = hunk_data(&ds.lines, start, end);
    apply_hunk_to_buffer(editor, &buf_lines, &deleted_text, insert_line);
    Ok("Hunk reverted".to_string())
}

/// `[start, end)` of the run of changed lines containing `cursor`.
fn hunk_bounds(lines: &[DiffLine], cursor: usize) -> (usize, usize) {
    let mut start = cursor;
    while start > 0 && is_change(&lines[start - 1]) {
        start -= 1;
    }
    let mut end = cursor + 1;
    while end < lines.len() && is_change(&lines[end]) {
        end += 1;
    }
    (start, end)
}

/// Added buffer lines, deleted original text, and where to re-insert the
/// deleted text when the hunk added nothing.
fn hunk_data(lines: &[DiffLine], start: usize, end: usize) -> (Vec<usize>, Vec<String>, usize) {
    let mut buf_lines: Vec<usize> = Vec::new();
    let mut deleted_text: Vec<String> = Vec::new();
    for line in &lines[start..end] {
        match line {
            DiffLine::Added { buf_line } => buf_lines.push(*buf_line),
            DiffLine::Deleted { text, .. } => deleted_text.push(text.clone()),
            _ => {}
        }
    }
    let insert_line = if buf_lines.is_empty() && start > 0 {
        match &lines[start - 1] {
            DiffLine::Context { buf_line, .. } | DiffLine::Added { buf_line } => buf_line + 1,
            _ => 0,
        }
    } else {
        0
    };
    (buf_lines, deleted_text, insert_line)
}

/// Apply a hunk revert to the buffer: remove added lines and insert deleted text.
///
/// - `buf_lines`: buffer line indices that were added (to be deleted on revert)
/// - `deleted_text`: original lines that were deleted (to be re-inserted on revert)
/// - `insert_line`: fallback insertion point when `buf_lines` is empty
fn apply_hunk_to_buffer(editor: &mut Editor, buf_lines: &[usize], deleted_text: &[String], insert_line: usize) {
    let mut buf = editor.buf();
    buf.begin_group();
    if !buf_lines.is_empty() {
        let first = buf_lines[0];
        let last = buf_lines[buf_lines.len() - 1];
        let start_off = buf.line_col_to_offset(first, 0).unwrap_or(0);
        let end_off = if last + 1 < buf.line_count() {
            buf.line_col_to_offset(last + 1, 0).unwrap_or(buf.len())
        } else {
            buf.len()
        };
        if end_off > start_off {
            buf.delete(start_off, end_off);
        }
        if !deleted_text.is_empty() {
            let insert = deleted_text.join("\n") + "\n";
            let off = buf.line_col_to_offset(first, 0).unwrap_or(buf.len());
            buf.insert(off, &insert);
        }
    } else if !deleted_text.is_empty() {
        let insert = deleted_text.join("\n") + "\n";
        let off = buf.line_col_to_offset(insert_line, 0).unwrap_or(buf.len());
        buf.insert(off, &insert);
    }
    buf.end_group();
    drop(buf);
    editor.clamp_cursor();
}
