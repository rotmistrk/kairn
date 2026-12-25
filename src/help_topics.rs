//! Help topic registry and content generation.
//!
//! Every page is reachable from the overview: the topics below, and a
//! "Keys of '<class>'" page for every binding class without a topic of its
//! own (read from the live bindings, so a new class shows up by itself).

use txv_core::key_help::KeyHelpEntry;

use crate::help_topic_commands::help_commands;
use crate::help_topic_hooks::help_hooks;
use crate::help_topic_keymap::help_keymap;
use crate::help_topic_keys::{class_page, class_section, help_keys_from_bindings};
use crate::help_topic_markdown::help_markdown;
use crate::help_topic_mcp::help_mcp;
use crate::help_topic_select::help_select;
use crate::help_topic_tcl::help_tcl;
use crate::help_topic_tutorial::help_tutorial;
use crate::help_topic_views::{help_csv, help_editor, help_struct, help_terminal, help_todo, help_tree};
use crate::scan::help::help_scan;

/// (topic, what it is), in the order the overview lists them.
pub const TOPICS: &[(&str, &str)] = &[
    ("tutorial", "Quick start"),
    ("keys", "Key bindings reference: every key, M-x commands"),
    ("commands", "M-x commands"),
    ("editor", "Editor (vim) keys and ex commands"),
    ("tree", "File tree keys"),
    ("markdown", "Markdown: tables in .md files and todo notes"),
    ("csv", "CSV/TSV table keys"),
    ("select", "Query a CSV table with :select"),
    ("struct", "Structured (JSON) view keys"),
    ("todo", "Todo panel keys"),
    ("terminal", "Terminal tabs: scroll mode, PgUp, peek"),
    ("keymap", "Rebinding keys; what the status bar shows"),
    ("tcl", "Tcl scripting"),
    ("hooks", "Event hooks"),
    ("mcp", "MCP server and tool permissions"),
    ("scan", "Scan limits in large directories, ~ and /"),
];

/// Binding classes whose keys are on a topic page (not listed apart).
const CLASSES_ON_TOPICS: &[&str] = &[
    "tree",
    "csv",
    "struct",
    "todo",
    "terminal",
    "editor.normal",
    "editor.insert",
    "editor.visual",
    "md-table.normal",
    "md-table.insert",
];

/// All topic names (for `:help <Tab>`).
pub fn topic_names() -> Vec<&'static str> {
    TOPICS.iter().map(|(name, _)| *name).collect()
}

/// Generate content for a help topic. Empty string means overview.
pub fn generate_topic(topic: &str, bindings: &[KeyHelpEntry]) -> String {
    match topic {
        "" => overview(bindings),
        "keys" => help_keys_from_bindings(bindings),
        "tcl" => help_tcl(),
        "mcp" => help_mcp(),
        "scan" => help_scan(),
        "hooks" => help_hooks(),
        "commands" => help_commands(),
        "keymap" => help_keymap(),
        "editor" => help_editor(bindings),
        "tree" => help_tree(bindings),
        "markdown" => help_markdown(bindings),
        "csv" => help_csv(bindings),
        "select" => help_select(),
        "struct" => help_struct(bindings),
        "todo" => help_todo(bindings),
        "terminal" => help_terminal(bindings),
        "tutorial" => help_tutorial(),
        _ => class_or_unknown(topic, bindings),
    }
}

/// The binding classes without a topic of their own, in registry order.
pub fn other_classes(bindings: &[KeyHelpEntry]) -> Vec<&str> {
    let mut classes: Vec<&str> = Vec::new();
    for group in bindings.iter().map(KeyHelpEntry::group) {
        if !CLASSES_ON_TOPICS.contains(&group) && !classes.contains(&group) {
            classes.push(group);
        }
    }
    classes
}

const BANNER: &str = "\
╦╔═╔═╗╦╦═╗╔╗╔  Help
╠╩╗╠═╣║╠╦╝║║║
╩ ╩╩ ╩╩╩╚═╝╚╝

Move to a → line and press Enter (keymap list help) to open it.

";

fn overview(bindings: &[KeyHelpEntry]) -> String {
    let mut s = String::from(BANNER);
    s.push_str("Topics:\n");
    for (name, what) in TOPICS {
        s.push_str(&crossref(name, what));
    }
    s.push_str("\nKeys of the other views and key classes:\n");
    for class in other_classes(bindings) {
        s.push_str(&crossref(class, &format!("Keys of '{class}'")));
    }
    s.push('\n');
    s.push_str(&class_section(
        bindings,
        "help",
        "Moving in the help (keymap list help)",
    ));
    s
}

/// "  → :help keys        All key bindings" (a line Enter follows).
fn crossref(topic: &str, what: &str) -> String {
    format!("  → :help {topic:<16} {what}\n")
}

/// The topic a "→ :help <topic>  what" line opens; "→ :help   what" (no
/// topic right after the prefix) opens the overview (""). None: not a
/// cross-reference.
pub fn crossref_target(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix("→ :help ")?;
    if rest.starts_with(char::is_whitespace) {
        return Some("");
    }
    Some(rest.split_whitespace().next().unwrap_or(""))
}

/// A binding class without its own page: its live keys (e.g. `git`).
fn class_or_unknown(topic: &str, bindings: &[KeyHelpEntry]) -> String {
    if bindings.iter().any(|e| e.group() == topic) {
        return class_page(bindings, topic, &format!("Keys of '{topic}'"), "");
    }
    unknown_topic(topic)
}

fn unknown_topic(topic: &str) -> String {
    let mut s = format!("Unknown help topic: {topic}\n\nAvailable topics:\n");
    for (name, what) in TOPICS {
        s.push_str(&crossref(name, what));
    }
    s.push_str(&crossref("", "Overview (every page)"));
    s
}
