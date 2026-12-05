//! Help topic: per-view key bindings (editor, tree, csv, struct, todo).

use txv_core::key_help::KeyHelpEntry;

use crate::help_topic_keys::{class_page, class_section};

pub(crate) fn help_editor() -> String {
    let mut s = help_editor_normal();
    s.push_str(help_editor_extras());
    s
}

fn help_editor_normal() -> String {
    "\
─── Editor — Normal Mode ─────────────────────
  h/j/k/l         Move left/down/up/right
  w / b / e       Word forward / backward / end
  0 / $ / ^       Line start / end / first non-blank
  gg / G          File start / end
  f/F/t/T <ch>    Find char forward/back, till
  %               Match bracket

  i / a / I / A   Insert (before/after/start/end)
  o / O           Open line below / above
  dd / yy / p     Delete line / yank line / paste
  u / Ctrl-R      Undo / redo
  . (dot)         Repeat last edit
  v / V           Visual / visual-line mode
  >> / <<         Indent / unindent
  /pattern        Search forward
  n / N           Next / previous match

─── Editor — LSP ─────────────────────────────
  gd              Go to definition
  gr              Find references
  gR              Rename symbol
  K               Hover info
"
    .to_string()
}

fn help_editor_extras() -> &'static str {
    "\
─── Editor — Ex Commands (:) ─────────────────
  :w  :q  :wq     Save / close / save+close
  :%s/pat/rep/g   Substitute
  :diff            Diff vs HEAD
  :diff -y         Side-by-side diff
  :blame / :noblame

─── Editor — Diff Mode ───────────────────────
  j/k  n/N  g/G   Navigate
  R               Revert hunk
  Enter           Exit diff, jump to line

See also:
  → :help keys        All key bindings
  → :help             Back to overview
"
}

pub(crate) fn help_tree(entries: &[KeyHelpEntry]) -> String {
    let notes = "\
The M-f (Option-f) keys prefill an M-x line (new-file, new-dir,
delete-file, rename-file, copy-file) that you complete and confirm.

";
    class_page(entries, "tree", "File Tree", notes)
}

/// The CSV/TSV table view's keys (live, class `csv`) and notes, without
/// the "See also" footer (the overview and the global help include this).
pub(crate) fn help_csv_body(entries: &[KeyHelpEntry]) -> String {
    let mut s = class_section(entries, "csv", "CSV/TSV Table View (keymap list csv)");
    s.push_str(
        "\
  :w              Save (also :save / :write)
  :w FILE         Write the table (or a query result) to another file
  :select QUERY   Query the table (:help select); :noselect to return

Leading # lines (title, export notes) are not rows and are saved as
they were. A # line with one name per column, like #id,name,salary,
is the header row, whether it comes before or after the comments.

",
    );
    s
}

pub(crate) fn help_csv(entries: &[KeyHelpEntry]) -> String {
    let mut s = help_csv_body(entries);
    s.push_str(
        "\
See also:
  → :help keys        All key bindings
  → :help             Back to overview
",
    );
    s
}

pub(crate) fn help_struct(entries: &[KeyHelpEntry]) -> String {
    let notes = "  :w              Save (also :save / :write)\n\n";
    class_page(entries, "struct", "Structured View (JSON/JSONC/JSONL)", notes)
}

pub(crate) fn help_todo(entries: &[KeyHelpEntry]) -> String {
    let notes = "Items are kept in .kairn.todo in the project root.\n\n";
    class_page(entries, "todo", "Todo Panel", notes)
}
