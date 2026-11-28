//! CSV writing — the table back to text, quoting fields that need it.

use crate::csv_prelude::CsvPrelude;

/// The whole file: the `#` prelude (with the header in it, when that is
/// where the column names came from), then the header row, then the rows.
pub fn serialize(prelude: &CsvPrelude, headers: Option<&[String]>, rows: &[Vec<String>], delimiter: char) -> String {
    let mut out = String::new();
    prelude.write(&mut out, headers, delimiter);
    if let Some(hdrs) = headers.filter(|_| !prelude.has_header()) {
        serialize_row(&mut out, hdrs, delimiter);
    }
    for row in rows {
        serialize_row(&mut out, row, delimiter);
    }
    out
}

/// One row and its line ending; fields with the delimiter, a quote or a
/// newline are quoted.
pub(crate) fn serialize_row(out: &mut String, fields: &[String], delimiter: char) {
    for (i, field) in fields.iter().enumerate() {
        if i > 0 {
            out.push(delimiter);
        }
        if field.contains(delimiter) || field.contains('"') || field.contains('\n') {
            out.push('"');
            out.push_str(&field.replace('"', "\"\""));
            out.push('"');
        } else {
            out.push_str(field);
        }
    }
    out.push('\n');
}
