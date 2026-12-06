//! The status bar's default entries and the prefixes and local keys that
//! go with the default bindings: today's bar, written as data.

use std::time::Duration;

use super::prefix_decl::PrefixDecl;
use super::registry::BindingRegistry;
use super::status_entry::StatusEntry;
use super::status_layout::StatusLayout;
use txv_core::keymap::KeySeq;

/// (command or prefix id, label, priority). No label: the binding's, else
/// the default (`~%k~:%c`, a prefix `~%k~…`).
const DEFAULT_ENTRIES: &[(&str, Option<&str>, i32)] = &[
    ("help", Some("~%k~:Help"), 6),
    ("zoom", Some("~%k~:Zoom"), 5),
    ("messages", Some("~%k~:Msg"), 5),
    ("quit", Some("~%k~:Quit"), 9),
    ("win", None, 6),
    ("file", None, 8),
    ("progress", Some("~%k~:▶"), 8),
    ("pause", Some("~%k~:⏸"), 8),
    ("priority-up", Some("~%k~:+prio"), 8),
    ("loe-up", Some("~%k~:>loe"), 8),
];

/// (class, keys, id, label, priority) of the default prefixes.
const DEFAULT_PREFIXES: &[(&str, &str, &str, &str, i32)] = &[
    ("tree", "M-f", "file", "~%k~:File", 8),
    ("global", "C-w", "win", "~%k~…", 6),
];

/// (class, keys): view keys that run before a global key of the same name.
const DEFAULT_LOCAL_KEYS: &[(&str, &str)] = &[("editor.insert", "C-p")];

/// With no paging key, an opened menu that does not fit turns its pages
/// by itself this often.
const DEFAULT_PAGING_EVERY: Duration = Duration::from_secs(2);

/// What the bar shows when the config sets nothing.
pub fn default_status_layout() -> StatusLayout {
    let entries = DEFAULT_ENTRIES
        .iter()
        .map(|(name, label, priority)| {
            StatusEntry::new(name)
                .with_label(label.map(str::to_string))
                .with_priority(*priority)
        })
        .collect();
    let mut layout = StatusLayout::new(entries);
    layout.set_paging(None, Some(DEFAULT_PAGING_EVERY));
    layout
}

/// Declare the default prefixes and local keys; errors are bugs (a test).
pub fn apply_default_prefixes(reg: &mut BindingRegistry, errors: &mut Vec<String>) {
    for (class, keys, id, label, priority) in DEFAULT_PREFIXES {
        let declared = KeySeq::parse(keys).map_err(|e| e.to_string()).and_then(|seq| {
            let decl = PrefixDecl::new(seq)
                .with_id(Some(id.to_string()))
                .with_label(Some(label.to_string()))
                .with_priority(*priority);
            reg.class_mut(class).map(|c| c.declare_prefix(decl))
        });
        if let Err(e) = declared {
            errors.push(format!("default prefix {class} {keys}: {e}"));
        }
    }
    for (class, keys) in DEFAULT_LOCAL_KEYS {
        if let Err(e) = reg.mark_local(class, keys) {
            errors.push(format!("default local key {class} {keys}: {e}"));
        }
    }
}
