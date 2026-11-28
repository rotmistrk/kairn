// Marker for mcp-lint: #[cfg(test)]
use std::cell::Cell;

use super::*;
use crate::md_table::test_fixture::runbook;

const AVAIL: usize = 100;

/// A cursor at table column `x` in a cell whose left border is there too.
fn at(x: usize) -> Option<(usize, usize)> {
    Some((x, x))
}
/// Narrower than the table's minimum width, so it must scroll.
const NARROW: usize = 20;

fn synced(doc: &str, revision: u64, avail: usize) -> TableCache {
    let mut cache = TableCache::default();
    cache.sync(revision, avail, 14, || doc.to_string());
    cache
}

#[test]
fn tables_are_found_and_looked_up_by_any_of_their_lines() {
    let doc = runbook(12);
    let cache = synced(&doc, 1, AVAIL);
    let lines: Vec<&str> = doc.lines().collect();
    let first = lines.iter().position(|l| l.starts_with("| service")).unwrap_or(0);
    for line in first..first + 6 {
        assert_eq!(cache.table_start(line), Some(first), "line {line}");
    }
    assert_eq!(cache.table_start(first - 1), None, "the paragraph above");
    assert_eq!(cache.table_start(first + 6), None, "the blank line below");
    assert_eq!(cache.table_start(0), None);
    assert_eq!(cache.table_start(100_000), None);
    let quoted = lines.iter().position(|l| l.starts_with("> | quoted")).unwrap_or(0);
    assert_eq!(cache.table_start(quoted), None, "a quoted table is not drawn");
}

#[test]
fn sync_reloads_only_when_something_changed() {
    let calls = Cell::new(0);
    let doc = runbook(3);
    let mut cache = TableCache::default();
    let load = || {
        calls.set(calls.get() + 1);
        doc.clone()
    };
    cache.sync(5, AVAIL, 14, load);
    cache.sync(5, AVAIL, 14, load);
    cache.sync(5, AVAIL, 14, load);
    assert_eq!(calls.get(), 1, "same revision, width and minimum: no reload");
    cache.sync(6, AVAIL, 14, load);
    assert_eq!(calls.get(), 2, "the text changed");
    cache.sync(6, AVAIL - 10, 14, load);
    assert_eq!(calls.get(), 3, "the pane changed width");
    cache.sync(6, AVAIL - 10, 20, load);
    assert_eq!(calls.get(), 4, "the minimum changed");
}

#[test]
fn a_layout_is_built_for_the_pane_width_it_was_synced_with() {
    let doc = runbook(2);
    let first = doc.lines().position(|l| l.starts_with("| service")).unwrap_or(0);
    let mut wide = synced(&doc, 1, 120);
    let mut narrow = synced(&doc, 1, 40);
    let w = wide.layout(first).map(TableLayout::width);
    let n = narrow.layout(first).map(TableLayout::width);
    assert_eq!(w, Some(65));
    assert!(
        n.is_some_and(|n| n >= 65),
        "text columns are already at their minimum: {n:?}"
    );
    assert!(wide.layout(first + 100).is_none(), "no table there");
}

#[test]
fn crlf_text_is_split_cleanly() {
    let cache = synced("# T\r\n\r\n| a | b |\r\n|---|---|\r\n| 1 | 2 |\r\n", 1, AVAIL);
    assert_eq!(cache.line(2), Some("| a | b |"));
    assert_eq!(cache.table_start(4), Some(2));
}

#[test]
fn a_table_that_fits_is_never_scrolled() {
    let doc = runbook(1);
    let first = doc.lines().position(|l| l.starts_with("| service")).unwrap_or(0);
    let mut cache = synced(&doc, 1, AVAIL);
    assert_eq!(cache.window(first, at(60)), 0);
    assert_eq!(cache.window(first, None), 0);
}

#[test]
fn the_window_follows_the_cursor_only_as_far_as_needed() {
    let table = "| step | notes |\n|---|---|\n| a | https://example.com/runbooks/rollback-procedure-for-region-seven |";
    let mut cache = synced(table, 1, NARROW);
    let total = cache.layout(0).map_or(0, TableLayout::width);
    assert!(total > NARROW, "minimum widths are wider than the pane: {total}");
    assert_eq!(cache.window(0, at(5)), 0, "cursor in view: no scroll");
    let off = cache.window(0, at(total - 2));
    assert_eq!(off, total - 2 + 1 - NARROW, "cursor at the right edge");
    assert_eq!(cache.window(0, at(total - 10)), off, "still in view: stays put");
    assert_eq!(
        cache.window(0, at(off - 3)),
        off - 3,
        "left of the window: scrolls back just enough"
    );
    assert_eq!(
        cache.window(0, at(total + 50)),
        total - NARROW,
        "never past the right end"
    );
}

#[test]
fn the_scroll_survives_a_reload_when_the_table_is_still_there() {
    let table = "| step | notes |\n|---|---|\n| a | https://example.com/runbooks/rollback-procedure-for-region-seven |";
    let mut cache = synced(table, 1, NARROW);
    let total = cache.layout(0).map_or(0, TableLayout::width);
    let off = cache.window(0, at(total - 1));
    cache.sync(2, NARROW, 14, || table.to_string());
    assert_eq!(cache.window(0, None), off, "same table, same scroll");
    cache.sync(3, NARROW, 14, || "no tables here".to_string());
    assert_eq!(cache.window(0, None), 0, "table gone: scroll forgotten");
}

#[test]
fn scrolling_left_also_shows_the_cells_left_edge_when_it_fits() {
    let table = "| step | notes |\n|---|---|\n| a | https://example.com/runbooks/rollback-procedure-for-region-seven |";
    let mut cache = synced(table, 1, NARROW);
    let total = cache.layout(0).map_or(0, TableLayout::width);
    cache.window(0, at(total - 1));
    // Cursor back in the first cell, in padding 3 columns after its border.
    let off = cache.window(0, Some((0, 3)));
    assert_eq!(off, 0, "the left border comes into view with the cursor");
    // The cell's edge is further left than the pane is wide: the cursor wins.
    assert!(total > NARROW + 1, "{total}");
    let off = cache.window(0, Some((0, total - 1)));
    assert_eq!(off, total - NARROW, "cursor at the right edge, edge out of view");
}
