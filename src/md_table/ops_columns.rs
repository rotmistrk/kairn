//! Changing a table's columns: split a cell in two, merge two columns.
//!
//! Both work on the parsed table and give the changed table plus where the
//! cursor goes; writing it back aligned is `TableEdit::of`.

use super::align::Align;
use super::cell_pos::CellPos;
use super::table::MdTable;

/// Split the cell at `pos` where the cursor is: the text after the cursor
/// becomes a new cell to its right, and every other row (and the delimiter
/// row) gets an empty cell there. The cursor goes to the start of the new
/// cell. None on the delimiter row or past the row's last cell.
pub fn split_cell(table: &MdTable, pos: CellPos) -> Option<(MdTable, CellPos)> {
    let (line, k) = (pos.line(), pos.cell());
    let cells = table.cells(line)?;
    let (left, right) = split_text(cells.get(k)?, pos.offset());
    let mut header = table.header().to_vec();
    let mut rows = table.rows().to_vec();
    each_row(&mut header, &mut rows, |l, cells| {
        pad_to(cells, k + 1);
        if l == line {
            cells[k] = left.clone();
            cells.insert(k + 1, right.clone());
        } else {
            cells.insert(k + 1, String::new());
        }
    });
    let mut aligns = table.aligns().to_vec();
    aligns.resize(aligns.len().max(k + 1), Align::Default);
    aligns.insert(k + 1, Align::Default);
    Some((MdTable::from_parts(header, aligns, rows), CellPos::new(line, k + 1, 0)))
}

/// Merge column `k` into the column before it, in every row: the texts are
/// joined with a space (header names too), the delimiter row loses its
/// cell and keeps the left column's alignment. The cursor, on table line
/// `line`, goes to where the two texts meet. None for the first column.
pub fn merge_columns(table: &MdTable, k: usize, line: usize) -> Option<(MdTable, CellPos)> {
    if k == 0 || k >= table.ncols() {
        return None;
    }
    let mut header = table.header().to_vec();
    let mut rows = table.rows().to_vec();
    let mut meet = 0;
    each_row(&mut header, &mut rows, |l, cells| {
        if cells.len() <= k {
            return;
        }
        let right = cells.remove(k);
        if l == line {
            meet = cells[k - 1].chars().count();
        }
        cells[k - 1] = join(&cells[k - 1], &right);
    });
    let mut aligns = table.aligns().to_vec();
    if aligns.len() > k {
        aligns.remove(k);
    }
    Some((
        MdTable::from_parts(header, aligns, rows),
        CellPos::new(line, k - 1, meet),
    ))
}

/// Run `f` on the header (line 0) and every body row (lines 2 and up).
fn each_row(header: &mut Vec<String>, rows: &mut [Vec<String>], mut f: impl FnMut(usize, &mut Vec<String>)) {
    f(0, header);
    for (i, row) in rows.iter_mut().enumerate() {
        f(i + 2, row);
    }
}

fn pad_to(cells: &mut Vec<String>, len: usize) {
    while cells.len() < len {
        cells.push(String::new());
    }
}

/// `text` cut at character `offset`, each side trimmed. An offset inside
/// an escaped pipe (`\|`) moves back before the backslash.
fn split_text(text: &str, offset: usize) -> (String, String) {
    let chars: Vec<char> = text.chars().collect();
    let mut at = offset.min(chars.len());
    if at > 0 && chars[at - 1] == '\\' && chars.get(at) == Some(&'|') {
        at -= 1;
    }
    let left: String = chars[..at].iter().collect();
    let right: String = chars[at..].iter().collect();
    (left.trim_end().to_string(), right.trim_start().to_string())
}

fn join(left: &str, right: &str) -> String {
    match (left.is_empty(), right.is_empty()) {
        (_, true) => left.to_string(),
        (true, false) => right.to_string(),
        (false, false) => format!("{left} {right}"),
    }
}
