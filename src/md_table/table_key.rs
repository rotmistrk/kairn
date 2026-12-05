//! Which keys do something special inside a Markdown table, and what.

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

use TableKey::*;

/// (name, help, key) — the actions of classes `md-table.normal` and
/// `md-table.insert`.
pub const TABLE_ACTIONS: &[(&str, &str, TableKey)] = &[
    ("next-cell", "Next cell (adds a row at the end)", NextCell),
    ("prev-cell", "Previous cell", PrevCell),
    ("row-down", "Same column, next row (adds a row at the end)", RowDown),
    ("break", "A line break inside the cell (<br>)", Break),
    ("pipe", "Split the cell: a new column", Pipe),
    (
        "backspace",
        "Delete back; at a cell start, merge with the column before",
        Backspace,
    ),
    ("delete", "Delete; at a cell end, merge with the next column", Delete),
    ("literal", "Next | is text, not a column", Literal),
    ("left", "Left, inside the cell", Left),
    ("right", "Right, inside the cell", Right),
    ("up", "Up a row, same column", Up),
    ("down", "Down a row, same column", Down),
    ("cell-start", "Start of the cell", CellStart),
    ("cell-end", "End of the cell", CellEnd),
    ("row-start", "First cell of the row", RowStart),
    ("row-end", "Last cell of the row", RowEnd),
    ("word-start", "Next word, crossing cells", WordStart),
    ("word-back", "Previous word, crossing cells", WordBack),
    ("word-end", "Word end, crossing cells", WordEnd),
    ("column-select", "Select whole columns", ColumnSelect),
    ("paste", "Paste rows or columns after", Paste),
    ("paste-before", "Paste rows or columns before", PasteBefore),
    ("open-below", "New row below", OpenBelow),
    ("open-above", "New row above", OpenAbove),
    ("append-cell", "Insert at the cell end", AppendCell),
    ("insert-cell", "Insert at the cell start", InsertCell),
    ("delete-cell", "Clear the cell", DeleteCell),
    ("change-cell", "Change the cell", ChangeCell),
    ("leave", "Leave insert mode (the table is aligned)", Leave),
];

/// Keys both modes share.
const COMMON: &[(&str, &str)] = &[
    ("Tab", "next-cell"),
    ("BackTab", "prev-cell"),
    ("Enter", "row-down"),
    ("Left", "left"),
    ("Right", "right"),
    ("Up", "up"),
    ("Down", "down"),
    ("Home", "cell-start"),
    ("End", "cell-end"),
];

/// Normal mode, inside a rendered table.
pub const TABLE_NORMAL_KEYS: &[(&str, &str)] = &[
    ("M-Enter", "row-down"),
    ("h", "left"),
    ("l", "right"),
    ("j", "down"),
    ("k", "up"),
    ("0", "row-start"),
    ("$", "row-end"),
    ("w", "word-start"),
    ("b", "word-back"),
    ("e", "word-end"),
    ("C-v", "column-select"),
    ("p", "paste"),
    ("P", "paste-before"),
    ("o", "open-below"),
    ("O", "open-above"),
    ("A", "append-cell"),
    ("I", "insert-cell"),
    ("D", "delete-cell"),
    ("C", "change-cell"),
];

/// Insert mode, inside a rendered table.
pub const TABLE_INSERT_KEYS: &[(&str, &str)] = &[
    ("M-Enter", "break"),
    ("|", "pipe"),
    ("C-v", "literal"),
    ("Backspace", "backspace"),
    ("Delete", "delete"),
    ("Esc", "leave"),
];

/// The default keys of a mode: the shared ones and its own.
pub fn table_default_keys(insert: bool) -> Vec<(&'static str, &'static str)> {
    let own = if insert {
        TABLE_INSERT_KEYS
    } else {
        TABLE_NORMAL_KEYS
    };
    COMMON.iter().chain(own).copied().collect()
}

/// The table key an action name stands for.
pub fn table_key_named(name: &str) -> Option<TableKey> {
    TABLE_ACTIONS.iter().find(|(n, _, _)| *n == name).map(|(_, _, k)| *k)
}
