//! Finding pipe tables in a Markdown document.
//!
//! A table is a header line with an unescaped `|`, a delimiter row with
//! the same cell count right below it, and the body lines after that up
//! to the first line without a `|` (a blank line, a heading, a
//! paragraph). Lines inside ``` / ~~~ fences, indented code (4+ spaces)
//! and block-quote or list-item lines are never table lines.

use std::ops::Range;

use super::split::{has_pipe, split_row};
use super::table::parse_delimiter;

/// Line ranges (end exclusive) of every table in `lines`.
pub fn find_tables(lines: &[&str]) -> Vec<Range<usize>> {
    let mut tables = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut i = 0;
    while i < lines.len() {
        if let Some(next) = fence_state(lines[i], fence) {
            fence = next;
            i += 1;
            continue;
        }
        if fence.is_none() && i + 1 < lines.len() && starts_table(lines[i], lines[i + 1]) {
            let end = body_end(lines, i + 2);
            tables.push(i..end);
            i = end;
            continue;
        }
        i += 1;
    }
    tables
}

/// The table containing line `line`, if any.
pub fn table_at(lines: &[&str], line: usize) -> Option<Range<usize>> {
    find_tables(lines).into_iter().find(|r| r.contains(&line))
}

fn starts_table(header: &str, delimiter: &str) -> bool {
    if !table_line(header) || !table_line(delimiter) {
        return false;
    }
    parse_delimiter(delimiter).is_some_and(|a| a.len() == split_row(header).len())
}

fn body_end(lines: &[&str], from: usize) -> usize {
    (from..lines.len())
        .find(|&j| !table_line(lines[j]) || fence_state(lines[j], None).is_some())
        .unwrap_or(lines.len())
}

/// A line that can belong to a table.
fn table_line(line: &str) -> bool {
    let indent = line.len() - line.trim_start_matches(' ').len();
    let rest = line.trim_start();
    indent < 4 && !line.starts_with('\t') && has_pipe(line) && !rest.starts_with('>') && !is_list_item(rest)
}

fn is_list_item(rest: &str) -> bool {
    let bullet = rest.starts_with(['-', '*', '+']) && rest[1..].starts_with(' ');
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    let ordered = digits > 0 && rest[digits..].starts_with(['.', ')']) && rest[digits + 1..].starts_with(' ');
    bullet || ordered
}

/// Some(new state) when `line` opens or closes a fence, given the open
/// fence (marker char, length); None when it does neither.
fn fence_state(line: &str, open: Option<(char, usize)>) -> Option<Option<(char, usize)>> {
    let rest = line.trim_start();
    let marker = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = rest.chars().take_while(|c| *c == marker).count();
    if len < 3 || line.len() - rest.len() > 3 {
        return None;
    }
    match open {
        None => Some(Some((marker, len))),
        Some((m, l)) if m == marker && len >= l && rest[len..].trim().is_empty() => Some(None),
        Some(_) => None,
    }
}
