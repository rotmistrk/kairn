//! Which keys do something special inside a Markdown table, and what.

use txv_core::event::KeyCode;

/// What a key does in a table cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableKey {
    NextCell,
    PrevCell,
    /// Same column, next row; adds a row at the end.
    RowDown,
    /// Insert `<br>` (a line break inside the cell).
    Break,
    /// Split the cell in two (a new column).
    Pipe,
    Backspace,
    Delete,
    /// Insert a pipe as text (after Ctrl-V).
    Literal,
    Left,
    Right,
    Up,
    Down,
    CellStart,
    CellEnd,
    RowStart,
    RowEnd,
    WordStart,
    WordBack,
    WordEnd,
    /// Ctrl-V: select whole columns.
    ColumnSelect,
    /// `p` / `P`: paste rows or columns after / before the cursor.
    Paste,
    PasteBefore,
    OpenBelow,
    OpenAbove,
    AppendCell,
    InsertCell,
    DeleteCell,
    ChangeCell,
    /// Leaving insert mode: the table is aligned first.
    Leave,
}

/// The key's meaning in a table, in insert mode or normal mode.
pub fn classify(code: KeyCode, alt: bool, ctrl: bool, insert: bool) -> Option<TableKey> {
    use TableKey::*;
    let common = match code {
        KeyCode::Tab => Some(NextCell),
        KeyCode::BackTab => Some(PrevCell),
        KeyCode::Enter if alt && insert => Some(Break),
        KeyCode::Enter => Some(RowDown),
        KeyCode::Left => Some(Left),
        KeyCode::Right => Some(Right),
        KeyCode::Up => Some(Up),
        KeyCode::Down => Some(Down),
        KeyCode::Home => Some(CellStart),
        KeyCode::End => Some(CellEnd),
        _ => None,
    };
    if common.is_some() {
        return common;
    }
    if insert {
        return insert_key(code, ctrl);
    }
    if ctrl && code == KeyCode::Char('v') {
        return Some(ColumnSelect);
    }
    if ctrl || alt {
        return None;
    }
    match code {
        KeyCode::Char(ch) => normal_key(ch),
        _ => None,
    }
}

fn insert_key(code: KeyCode, ctrl: bool) -> Option<TableKey> {
    match code {
        KeyCode::Char('|') if !ctrl => Some(TableKey::Pipe),
        KeyCode::Char('v') if ctrl => Some(TableKey::Literal),
        KeyCode::Backspace => Some(TableKey::Backspace),
        KeyCode::Delete => Some(TableKey::Delete),
        KeyCode::Esc => Some(TableKey::Leave),
        _ => None,
    }
}

fn normal_key(ch: char) -> Option<TableKey> {
    use TableKey::*;
    Some(match ch {
        'h' => Left,
        'l' => Right,
        'j' => Down,
        'k' => Up,
        '0' => RowStart,
        '$' => RowEnd,
        'w' => WordStart,
        'b' => WordBack,
        'e' => WordEnd,
        'p' => Paste,
        'P' => PasteBefore,
        'o' => OpenBelow,
        'O' => OpenAbove,
        'A' => AppendCell,
        'I' => InsertCell,
        'D' => DeleteCell,
        'C' => ChangeCell,
        _ => return None,
    })
}
