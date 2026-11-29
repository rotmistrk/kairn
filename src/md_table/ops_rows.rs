//! Adding a row to a table.

use super::cell_pos::CellPos;
use super::table::MdTable;

/// Insert an empty row as body row `index` (0 is just under the delimiter
/// row; past the end appends). The cursor goes to its first cell.
pub fn add_row(table: &MdTable, index: usize) -> (MdTable, CellPos) {
    let mut rows = table.rows().to_vec();
    let at = index.min(rows.len());
    rows.insert(at, vec![String::new(); table.ncols()]);
    let edited = MdTable::from_parts(table.header().to_vec(), table.aligns().to_vec(), rows);
    (edited, CellPos::new(at + 2, 0, 0))
}
