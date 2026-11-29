# Dirty table/tree tabs: close confirmation and CSV autosave

Requested 2025-11-29.

## Status

Implemented: close confirmation for CSV and JSON tabs (`y` saves, `n`
discards, Esc keeps; edits hidden behind a `:select` result count), quit
saves all kinds of tabs, `csv.autosave` / `csv.autosave-delay` and
`json.autosave` / `json.autosave-delay` (default off, 5 s). The clock runs
from when a tab first became unsaved, not from the last edit, so steady
editing still saves every delay. A failed save on close keeps the tab
open. Tests: `tests/dirty_tab_close.rs`, `tests/table_autosave.rs`,
`config_autosave_tests.rs`, `table_autosave_tests.rs`.

## Bug: closing an unsaved CSV or JSON tab loses the edits

Confirmed with a behavioral run: edit a cell in a CSV tab, close the tab
(`CM_TAB_CLOSE`): the tab closes at once, no question, the edit is gone.
`handle_tab_close` asks "Save changes?" only for editor tabs
(`active_editor_path` knows only `EditorView`), and `CsvView` has no
`can_close`; `StructuredView::can_close` always returns Ok.

Fix: every view with unsaved changes (`open_files::has_unsaved_changes`:
editor, CSV, structured) asks `Save changes? [y]es [n]o [Esc]cancel`
before its tab closes, whatever closes it (C-w, `:q`, the tab bar, a
file deleted on disk with unsaved changes already keeps the tab).
`y` saves then closes, `n` closes, Esc keeps the tab.
Tests: for CSV and JSON tabs, each answer; `:q`, `:q!`, `:wq`; a clean
tab closes without a question; closing with autosave on saves first.

## Setting: autosave for tables in tabular mode

Today `editor.autosave` / `editor.autosave-delay` apply to text editors
only. Add a separate pair for CSV/TSV (and decide for JSON trees) in
tabular mode:
- `csv.autosave` (bool) and `csv.autosave-delay` (seconds);
- default: off, since a table edit rewrites the whole file;
- never autosaves a `:select` result (read-only);
- documented in `doc/example-init.tcl` and the help;
- tests: edit, wait the delay (by real time), the file on disk changes;
  off means it does not; a failed write shows in the status bar and the
  message ring and the tab stays dirty.
