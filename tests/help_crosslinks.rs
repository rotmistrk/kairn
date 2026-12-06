// Marker for mcp-lint: #[cfg(test)]
//! The in-app help is one linked set of pages: every "→ :help <topic>"
//! line opens a real page, every topic and every binding class page can be
//! reached from the overview by following links, and the reference pages
//! name every Tcl command and hook event kairn has.

use std::collections::BTreeSet;

use kairn::help_topic_keys::help_entries;
use kairn::help_topics::{crossref_target, generate_topic, other_classes, TOPICS};
use kairn::scripting::hooks::HookEvent;
use txv_core::key_help::KeyHelpEntry;

fn entries() -> Vec<KeyHelpEntry> {
    txv_widgets::tiled_workspace::register_commands();
    kairn::commands::register_commands();
    help_entries(&kairn::keymap::default_bindings())
}

fn page(topic: &str, entries: &[KeyHelpEntry]) -> String {
    generate_topic(topic, entries)
}

fn links(text: &str) -> Vec<String> {
    text.lines().filter_map(crossref_target).map(str::to_string).collect()
}

/// Every page reachable from the overview ("" is the overview).
fn reachable(entries: &[KeyHelpEntry]) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut todo = vec![String::new()];
    while let Some(topic) = todo.pop() {
        if !seen.insert(topic.clone()) {
            continue;
        }
        todo.extend(links(&page(&topic, entries)));
    }
    seen
}

#[test]
fn every_link_opens_a_page() {
    let entries = entries();
    for topic in reachable(&entries) {
        let text = page(&topic, &entries);
        assert!(
            !text.starts_with("Unknown help topic"),
            "'{topic}' is linked but has no page"
        );
    }
}

#[test]
fn every_topic_and_class_page_is_reachable_from_the_overview() {
    let entries = entries();
    let seen = reachable(&entries);
    for (topic, _) in TOPICS {
        assert!(seen.contains(*topic), "topic '{topic}' cannot be reached");
    }
    for class in other_classes(&entries) {
        assert!(seen.contains(class), "class page '{class}' cannot be reached");
    }
}

#[test]
fn every_page_links_back_somewhere() {
    let entries = entries();
    for topic in reachable(&entries).into_iter().filter(|t| !t.is_empty()) {
        assert!(!links(&page(&topic, &entries)).is_empty(), "'{topic}' is a dead end");
    }
}

#[test]
fn a_link_without_a_topic_opens_the_overview() {
    assert_eq!(crossref_target("  → :help             Back to overview"), Some(""));
    assert_eq!(crossref_target("  → :help keys        All key bindings"), Some("keys"));
    assert_eq!(crossref_target("  :help keys"), None);
}

/// kairn's own Tcl commands: the engine's, less plain Tcl's.
fn kairn_commands() -> Vec<String> {
    let plain: BTreeSet<String> = rusticle::interpreter::Interpreter::new()
        .command_names()
        .into_iter()
        .collect();
    let mut engine = kairn::scripting::ScriptEngine::new(Some(kairn::mcp::permissions::new_permission_table()));
    engine.set_bindings(kairn::keymap::default_bindings());
    let mut names: Vec<String> = engine
        .command_names()
        .into_iter()
        .filter(|n| !plain.contains(n))
        .collect();
    names.sort();
    names
}

#[test]
fn the_tcl_page_names_every_kairn_command() {
    let tcl = page("tcl", &entries());
    let names = kairn_commands();
    assert!(names.len() >= 10, "{names:?}");
    for name in names {
        assert!(tcl.contains(&name), "':help tcl' does not mention '{name}'");
    }
}

#[test]
fn the_hooks_page_lists_every_event() {
    let hooks = page("hooks", &entries());
    for event in HookEvent::ALL.iter() {
        assert!(
            hooks.contains(event.as_str()),
            "':help hooks' misses '{}'",
            event.as_str()
        );
    }
}

#[test]
fn the_mcp_page_lists_every_tool() {
    let mcp = page("mcp", &entries());
    let tools = kairn::mcp::tools_defs::tool_definitions();
    for tool in tools.as_array().into_iter().flatten() {
        let name = tool.get("name").and_then(|n| n.as_str()).unwrap_or_default();
        assert!(mcp.contains(name), "':help mcp' misses '{name}'");
    }
}
