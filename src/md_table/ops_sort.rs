//! Sorting a table's rows by one column.
//!
//! The sort is stable: rows with equal keys keep their order. A column of
//! numbers sorts by value (`9` before `10`, `$1,200` as 1200); anything else
//! sorts as text, ignoring case. Empty cells go last in either direction.
//! The header and delimiter row stay put.

use std::cmp::Ordering;

use super::column_kind::ColumnKind;
use super::table::MdTable;

/// The sort key of one cell.
#[derive(Debug, PartialEq)]
enum Key {
    Empty,
    Number(f64),
    Text(String),
}

/// `table` with its rows sorted by column `col` (0-based), or None when
/// the table has no such column.
pub fn sort_rows(table: &MdTable, col: usize, descending: bool) -> Option<MdTable> {
    if col >= table.ncols() {
        return None;
    }
    let numeric = ColumnKind::of(table.column(col)) != ColumnKind::Text;
    let mut rows = table.rows().to_vec();
    rows.sort_by(|a, b| compare(&key(a, col, numeric), &key(b, col, numeric), descending));
    Some(MdTable::from_parts(
        table.header().to_vec(),
        table.aligns().to_vec(),
        rows,
    ))
}

fn key(row: &[String], col: usize, numeric: bool) -> Key {
    let cell = row.get(col).map_or("", |c| c.trim());
    if cell.is_empty() {
        return Key::Empty;
    }
    if numeric {
        if let Ok(n) = cell.replace(['$', ','], "").parse::<f64>() {
            return Key::Number(n);
        }
    }
    Key::Text(cell.to_lowercase())
}

fn compare(a: &Key, b: &Key, descending: bool) -> Ordering {
    let order = match (a, b) {
        (Key::Empty, Key::Empty) => return Ordering::Equal,
        (Key::Empty, _) => return Ordering::Greater,
        (_, Key::Empty) => return Ordering::Less,
        (Key::Number(x), Key::Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (Key::Text(x), Key::Text(y)) => x.cmp(y),
        // A stray text cell among numbers sorts after them.
        (Key::Number(_), Key::Text(_)) => Ordering::Less,
        (Key::Text(_), Key::Number(_)) => Ordering::Greater,
    };
    if descending {
        order.reverse()
    } else {
        order
    }
}
