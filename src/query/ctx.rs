//! Ctx — the row (or group of rows) an expression is evaluated on.

use super::notes::Notes;
use super::value::Value;

/// One row of the table.
pub type Row = Vec<String>;

static NO_ROW: Row = Vec::new();

/// Where an expression is evaluated. For a group, column references read
/// the group's first row and aggregates run over all of its rows.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    row: &'a Row,
    group: Option<&'a [&'a Row]>,
    notes: &'a Notes,
}

impl<'a> Ctx<'a> {
    pub fn of_row(row: &'a Row, notes: &'a Notes) -> Self {
        Self {
            row,
            group: None,
            notes,
        }
    }

    pub fn of_group(rows: &'a [&'a Row], notes: &'a Notes) -> Self {
        Self {
            row: rows.first().copied().unwrap_or(&NO_ROW),
            group: Some(rows),
            notes,
        }
    }

    pub fn cell(&self, col: usize) -> Value {
        Value::from_cell(self.row.get(col).map_or("", String::as_str))
    }

    /// The rows an aggregate runs over, None outside a group.
    pub fn group(&self) -> Option<&'a [&'a Row]> {
        self.group
    }

    pub fn notes(&self) -> &'a Notes {
        self.notes
    }

    /// A context for one row of this group.
    pub fn for_row(&self, row: &'a Row) -> Self {
        Self::of_row(row, self.notes)
    }
}
