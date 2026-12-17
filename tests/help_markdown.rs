// Marker for mcp-lint: #[cfg(test)]
//! `:help markdown`: the page for tables in .md files and todo notes.

use kairn::help_topic_keys::help_entries;
use kairn::help_topics::{generate_topic, other_classes, TOPICS};

fn entries() -> Vec<txv_core::key_help::KeyHelpEntry> {
    txv_widgets::tiled_workspace::register_commands();
    kairn::commands::register_commands();
    help_entries(&kairn::keymap::default_bindings())
}

#[test]
fn the_page_is_a_topic_in_the_overview() {
    assert!(TOPICS.iter().any(|(name, _)| *name == "markdown"));
    let overview = generate_topic("", &entries());
    assert!(overview.contains("→ :help markdown"), "{overview}");
}

#[test]
fn the_page_lists_the_live_table_keys_and_the_commands() {
    let page = generate_topic("markdown", &entries());
    assert!(page.contains("Next cell"), "table keys from the bindings:\n{page}");
    assert!(page.contains("Split the cell: a new column"), "{page}");
    for command in [":md-tables", ":fmt all", ":md-sort", "md.table-min-col", "todo notes"] {
        assert!(
            page.contains(command) || page.contains(&command.to_lowercase()),
            "{command}:\n{page}"
        );
    }
}

#[test]
fn the_table_key_classes_are_not_listed_apart() {
    let entries = entries();
    let others = other_classes(&entries);
    assert!(!others.contains(&"md-table.normal"), "{others:?}");
    assert!(!others.contains(&"md-table.insert"), "{others:?}");
}

#[test]
fn the_editor_page_links_to_it() {
    assert!(generate_topic("editor", &entries()).contains("→ :help markdown"));
}
