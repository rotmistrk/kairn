//! :help keys — generated from live status bar bindings and dispatch table.

use txv_core::key_help::KeyHelpEntry;

use crate::handler_exec::dispatch_table;
use crate::keymap::SharedBindings;

/// The live bindings of every class as help entries (group = class name).
pub fn help_entries(bindings: &SharedBindings) -> Vec<KeyHelpEntry> {
    bindings
        .read(|reg| {
            let mut entries = Vec::new();
            for class in reg.class_names() {
                let Ok(cb) = reg.class(class) else {
                    continue;
                };
                for (keys, target, help) in cb.describe() {
                    let action = if help.is_empty() {
                        target
                    } else {
                        format!("{target} — {help}")
                    };
                    entries.push(KeyHelpEntry::new(keys, action, class));
                }
            }
            entries
        })
        .unwrap_or_default()
}

/// The bindings of `class` as a help section: keys of the same action on
/// one line ("j, Down  down — Move down a row"), in binding order.
pub fn class_section(entries: &[KeyHelpEntry], class: &str, title: &str) -> String {
    let mut lines: Vec<(Vec<String>, String)> = Vec::new();
    for e in entries.iter().filter(|e| e.group() == class) {
        match lines.iter_mut().find(|(_, action)| action == e.action()) {
            Some((keys, _)) => keys.push(e.key().to_string()),
            None => lines.push((vec![e.key().to_string()], e.action().to_string())),
        }
    }
    let mut s = format!("─── {title} {}\n", "─".repeat(32));
    for (keys, action) in lines {
        s.push_str(&format!("  {:<15} {action}\n", keys.join(", ")));
    }
    s.push('\n');
    s
}

/// A view's help page: its live bindings, `notes`, and the footer.
pub fn class_page(entries: &[KeyHelpEntry], class: &str, title: &str, notes: &str) -> String {
    let mut s = class_section(entries, class, &format!("{title} (keymap list {class})"));
    s.push_str(notes);
    s.push_str(SEE_ALSO);
    s
}

/// The footer of the view help pages.
pub const SEE_ALSO: &str = "\
See also:
  → :help keys        All key bindings
  → :help             Back to overview
";

/// Generate help text from live binding entries + dispatch table.
pub fn help_keys_from_bindings(bindings: &[KeyHelpEntry]) -> String {
    let mut s = String::new();
    let mut last_group = String::new();
    for entry in bindings {
        if entry.group() != last_group {
            if !last_group.is_empty() {
                s.push('\n');
            }
            let g = entry.group();
            s.push_str(&format!("─── {g} ────────────────────\n"));
            last_group = entry.group().to_string();
        }
        let k = entry.key();
        let a = entry.action();
        s.push_str(&format!("  {k:<16}{a}\n"));
    }
    s.push_str("\n─── M-x Commands ──────────────────────\n");
    for entry in dispatch_table() {
        let name = entry.names[0];
        let aliases = if entry.names.len() > 1 {
            format!(" ({})", entry.names[1..].join(", "))
        } else {
            String::new()
        };
        s.push_str(&format!("  :{name}{aliases}\n"));
    }
    s.push_str("\n─── Per-View Keys ─────────────────────\n");
    s.push_str("  → :help editor    Editor (vim) keys\n");
    s.push_str("  → :help tree      File tree keys\n");
    s.push_str("  → :help csv       CSV view keys\n");
    s.push_str("  → :help struct    Structured view keys\n");
    s.push_str("  → :help todo      Todo tree keys\n");
    s.push_str("  → :help           Back to overview\n");
    s
}
