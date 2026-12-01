//! Taking columns out of a table and putting them in.

use super::align::Align;
use super::column_clip::ColumnClip;
use super::table::MdTable;

/// The columns `first..=last` (0-based) of `table`.
pub fn take_columns(table: &MdTable, first: usize, last: usize) -> ColumnClip {
    let pick = |row: &[String]| -> Vec<String> {
        (first..=last)
            .map(|c| row.get(c).cloned().unwrap_or_default())
            .collect()
    };
    let mut rows = vec![pick(table.header())];
    rows.extend(table.rows().iter().map(|r| pick(r)));
    let aligns = (first..=last).map(|c| table.align(c)).collect();
    ColumnClip::new(rows, aligns)
}

/// `table` without columns `first..=last`. None when that is every column
/// (there is no table left).
pub fn delete_columns(table: &MdTable, first: usize, last: usize) -> Option<MdTable> {
    if first == 0 && last + 1 >= table.ncols() {
        return None;
    }
    let keep = |row: &[String]| -> Vec<String> {
        row.iter()
            .enumerate()
            .filter(|(c, _)| *c < first || *c > last)
            .map(|(_, cell)| cell.clone())
            .collect()
    };
    let aligns = (0..table.ncols())
        .filter(|c| *c < first || *c > last)
        .map(|c| table.align(c))
        .collect::<Vec<Align>>();
    let rows = table.rows().iter().map(|r| keep(r)).collect();
    Some(MdTable::from_parts(keep(table.header()), aligns, rows))
}

/// `table` with the columns of `clip` inserted before column `at`
/// (`at == ncols` appends). A table with more rows than the clip gets
/// empty cells; rows the table does not have are dropped.
pub fn insert_columns(table: &MdTable, at: usize, clip: &ColumnClip) -> MdTable {
    let at = at.min(table.ncols());
    let splice = |row: &[String], extra: Vec<String>| -> Vec<String> {
        let mut cells = row.to_vec();
        cells.resize(cells.len().max(at), String::new());
        cells.splice(at..at, extra);
        cells
    };
    let from_clip = |i: usize| -> Vec<String> {
        clip.rows()
            .get(i)
            .cloned()
            .unwrap_or_else(|| vec![String::new(); clip.width()])
    };
    let header = splice(table.header(), from_clip(0));
    let rows = table
        .rows()
        .iter()
        .enumerate()
        .map(|(i, r)| splice(r, from_clip(i + 1)))
        .collect();
    let mut aligns: Vec<Align> = (0..table.ncols()).map(|c| table.align(c)).collect();
    aligns.splice(at..at, clip.aligns().iter().copied());
    MdTable::from_parts(header, aligns, rows)
}
