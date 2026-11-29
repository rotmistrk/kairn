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

/// Rows are only ever added at the end, so lines beyond `old` are new.
fn write_lines(buf: &mut PieceTable, first: usize, old: &[String], new: &[String]) {
    if new.len() > old.len() {
        append_lines(buf, first + old.len() - 1, &old[old.len() - 1], &new[old.len()..]);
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
