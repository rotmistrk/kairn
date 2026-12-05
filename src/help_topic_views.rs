//! Help topic: per-view key bindings (editor, tree, csv, struct, todo).

use txv_core::key_help::KeyHelpEntry;

use crate::help_topic_keys::{class_page, class_section};

pub(crate) fn help_editor(entries: &[KeyHelpEntry]) -> String {
    let mut s = class_section(
        entries,
        "editor.normal",
        "Editor — Normal Mode (keymap list editor.normal)",
    );
    s.push_str("  A count before a command repeats it (3j, 2dd); 12G and 12gg go to line 12.\n");
    s.push_str("  \"x before a yank or paste names register x.\n\n");
    s.push_str(&class_section(
        entries,
        "editor.insert",
        "Editor — Insert Mode (keymap list editor.insert)",
    ));
    s.push_str(&class_section(
        entries,
        "editor.visual",
        "Editor — Visual Modes (keymap list editor.visual)",
    ));
    s.push_str(help_editor_extras());
    s
}

fn help_editor_extras() -> &'static str {
    "\
─── Editor — Ex Commands (:) ─────────────────
  :w  :q  :wq     Save / close / save+close
  :%s/pat/rep/g   Substitute
  :diff            Diff vs HEAD
  :diff -y         Side-by-side diff
  :blame / :noblame

See also:
  → :help diff        Diff view keys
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
