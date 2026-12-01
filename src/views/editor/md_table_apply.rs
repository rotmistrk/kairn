//! Writing a changed table back into the buffer.

use crate::buffer::piece_table::PieceTable;
use txv_edit::editor::keymap::EditorMode;
use txv_edit::editor::Editor;

use crate::md_table::table_edit::TableEdit;

/// Replace the lines of the table at `first` (currently `old`) with the
/// edit's, and put the cursor where the edit says. Only lines that differ
/// are touched, so line endings survive. In normal mode the change is one
/// undo step; in insert mode it joins the session's step.
pub(crate) fn apply_table_edit(editor: &mut Editor, first: usize, old: &[String], edit: &TableEdit) {
    let changed = old.len() != edit.lines().len() || old.iter().zip(edit.lines()).any(|(a, b)| a != b);
    let grouped = changed && editor.mode() != EditorMode::Insert;
    if grouped {
        editor.buf().begin_group();
    }
    if changed {
        write_lines(&mut editor.buf(), first, old, edit.lines());
    }
    if grouped {
        editor.buf().end_group();
    }
    let (line, col) = edit.cursor();
    editor.place_cursor(first + line, col);
}

/// Lines beyond `old` in `new` are added after the table; lines of `old`
/// beyond `new` are removed from its end.
fn write_lines(buf: &mut PieceTable, first: usize, old: &[String], new: &[String]) {
    if new.len() > old.len() {
        append_lines(buf, first + old.len() - 1, &old[old.len() - 1], &new[old.len()..]);
    }
    if new.len() < old.len() {
        remove_tail(buf, first, old, new.len());
    }
    for (i, (was, now)) in old.iter().zip(new).enumerate().rev() {
        if was == now {
            continue;
        }
        if let Some(start) = buf.line_col_to_offset(first + i, 0) {
            buf.delete(start, start + was.len());
            buf.insert(start, now);
        }
    }
}

/// Remove the lines of `old` from index `keep` on (all of them for 0),
/// with their line breaks.
fn remove_tail(buf: &mut PieceTable, first: usize, old: &[String], keep: usize) {
    let last = first + old.len() - 1;
    let Some(last_start) = buf.line_col_to_offset(last, 0) else {
        return;
    };
    let last_end = last_start + old[old.len() - 1].len();
    if keep > 0 {
        if let Some(kept) = buf.line_col_to_offset(first + keep - 1, 0) {
            buf.delete(kept + old[keep - 1].len(), last_end);
        }
        return;
    }
    let Some(start) = buf.line_col_to_offset(first, 0) else {
        return;
    };
    let carriage = buf.line(last).is_some_and(|l| l.ends_with('\r'));
    let after = last_end + usize::from(carriage);
    match buf.line_col_to_offset(last + 1, 0) {
        Some(next) => buf.delete(start, next),
        None if start > 0 => {
            let before_cr = buf.line(first - 1).is_some_and(|l| l.ends_with('\r'));
            buf.delete(start - 1 - usize::from(before_cr), after.min(buf.len()));
        }
        None => buf.delete(start, after.min(buf.len())),
    }
}

/// Add `extra` lines after document line `last` (whose text is `text`),
/// with that line's ending.
fn append_lines(buf: &mut PieceTable, last: usize, text: &str, extra: &[String]) {
    let Some(start) = buf.line_col_to_offset(last, 0) else {
        return;
    };
    let crlf = buf.line(last).is_some_and(|l| l.ends_with('\r'));
    let eol = if crlf {
        "\r\n"
    } else {
        "\n"
    };
    let added: String = extra.iter().map(|l| format!("{eol}{l}")).collect();
    buf.insert(start + text.len(), &added);
}
