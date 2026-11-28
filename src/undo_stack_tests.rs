// Marker for mcp-lint: #[cfg(test)]
use std::mem::size_of;

use super::*;
use crate::settings::AppSettings;

/// The `undo.memory-mb` default.
fn default_budget() -> usize {
    AppSettings::default().undo_memory_bytes()
}

/// Header plus data rows, the shape the CSV view snapshots.
type Table = (Option<Vec<String>>, Vec<Vec<String>>);

const NAMES: [&str; 8] = [
    "Alice Chen",
    "Bob Martinez",
    "Carol Okafor",
    "Dmitri Volkov",
    "Elena Rossi",
    "Farah Haddad",
    "Gustav Lind",
    "Hana Sato",
];
const DEPARTMENTS: [&str; 5] = ["Engineering", "Marketing", "Finance", "Support", "Operations"];

/// An employee table like examples/table.csv, `rows` rows long.
fn employees(rows: usize) -> Table {
    let header = ["id", "name", "department", "salary", "start_date", "active", "rating"];
    let data = (0..rows)
        .map(|i| {
            vec![
                (i + 1).to_string(),
                NAMES[i % NAMES.len()].to_string(),
                DEPARTMENTS[i % DEPARTMENTS.len()].to_string(),
                format!("{}.{:02}", 52_000 + (i * 7_919) % 98_000, i % 100),
                format!("20{:02}-{:02}-{:02}", 10 + i % 15, 1 + i % 12, 1 + i % 28),
                (i % 3 != 0).to_string(),
                format!("{:.1}", 2.5 + (i % 25) as f64 / 10.0),
            ]
        })
        .collect();
    (Some(header.iter().map(|h| h.to_string()).collect()), data)
}

/// Raise the salary in row `row`, as a cell edit in the CSV view would.
fn raise(table: &mut Table, row: usize) {
    let cell = &mut table.1[row][3];
    *cell = format!("{cell}0");
}

/// Edit `edits` times, saving an undo point before each edit; returns the
/// table after every edit (index 0 = before any edit).
fn edit_history(stack: &mut UndoStack<Table>, rows: usize, edits: usize) -> Vec<Table> {
    let mut table = employees(rows);
    let mut states = vec![table.clone()];
    for e in 0..edits {
        stack.save_state(table.clone());
        raise(&mut table, e % rows);
        states.push(table.clone());
    }
    states
}

/// Undo until nothing is left; returns the states visited, newest first.
fn undo_all(stack: &mut UndoStack<Table>, current: &Table) -> Vec<Table> {
    stack.bookmark_current(current.clone());
    let mut visited = Vec::new();
    while let Some(state) = stack.undo() {
        visited.push(state.clone());
    }
    visited
}

#[test]
fn snapshot_size_counts_every_cell() {
    let table = employees(500);
    let text: usize = table.1.iter().flatten().map(String::len).sum();
    let bytes = table.snapshot_bytes();
    assert!(bytes > text, "{bytes} bytes must exceed the {text} bytes of cell text");
    assert!(
        bytes > 500 * 7 * size_of::<String>(),
        "per-cell overhead must be counted"
    );
}

#[test]
fn small_edits_keep_far_more_than_fifty_steps() {
    let mut stack = UndoStack::new(default_budget());
    let states = edit_history(&mut stack, 400, 300);
    let current = states[300].clone();
    let visited = undo_all(&mut stack, &current);
    assert_eq!(visited.len(), 300, "every edit of a small table must be undoable");
    assert_eq!(visited.last(), Some(&states[0]));
}

#[test]
fn budget_drops_the_oldest_steps() {
    let one = employees(400).snapshot_bytes();
    let mut stack = UndoStack::new(one * 5 + one / 2);
    let states = edit_history(&mut stack, 400, 20);
    assert!(
        stack.bytes() <= one * 5 + one / 2,
        "{} bytes over budget",
        stack.bytes()
    );
    let visited = undo_all(&mut stack, &states[20]);
    assert_eq!(visited.len(), 5);
    // Newest first: before edit 20, 19, ... 16.
    for (k, state) in visited.iter().enumerate() {
        assert_eq!(state, &states[19 - k], "undo step {k}");
    }
}

#[test]
fn document_larger_than_budget_still_undoes_one_step() {
    let mut stack = UndoStack::new(1);
    let states = edit_history(&mut stack, 300, 4);
    let visited = undo_all(&mut stack, &states[4]);
    assert_eq!(visited, vec![states[3].clone()]);
}

#[test]
fn redo_and_new_edits_keep_the_byte_count_exact() {
    let mut stack = UndoStack::new(default_budget());
    let states = edit_history(&mut stack, 250, 6);
    stack.bookmark_current(states[6].clone());
    assert_eq!(stack.undo(), Some(&states[5]));
    assert_eq!(stack.undo(), Some(&states[4]));
    assert_eq!(stack.redo(), Some(&states[5]));
    assert_eq!(stack.undo(), Some(&states[4]));

    // A new edit after undo drops the redo branch and its bytes.
    let mut table = states[4].clone();
    stack.save_state(table.clone());
    raise(&mut table, 100);
    assert!(!stack.can_redo());
    let expected: usize = states[..5].iter().map(SnapshotBytes::snapshot_bytes).sum();
    assert_eq!(stack.bytes(), expected);

    stack.clear();
    assert_eq!(stack.bytes(), 0);
    assert!(!stack.can_undo());
}

#[test]
fn json_text_snapshots_are_bounded_too() {
    let doc: String = (0..300)
        .map(|i| {
            format!(
                "{{\"id\": {i}, \"name\": \"{}\", \"active\": true}}\n",
                NAMES[i % NAMES.len()]
            )
        })
        .collect();
    let versions: Vec<String> = (0..10).map(|i| format!("{doc}{i}").as_str().to_owned()).collect();
    let one = versions[0].snapshot_bytes();
    assert!(versions.iter().all(|v| v.snapshot_bytes() == one));
    let mut stack = UndoStack::new(one * 3);
    for version in versions {
        stack.save_state(version);
    }
    assert_eq!(stack.bytes(), one * 3);
    let mut steps = 0;
    while stack.undo().is_some() {
        steps += 1;
    }
    assert_eq!(steps, 3);
}
