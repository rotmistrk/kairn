// Marker for mcp-lint: #[cfg(test)]
//! The CSV table help is one text, shown in the global help and in
//! `:help csv`; only the topic page has the "See also" footer.

use kairn::help_global::help_global;
use kairn::help_topics::generate_topic;

const TITLE: &str = "CSV/TSV Table View";

#[test]
fn the_global_help_and_the_topic_page_show_the_same_csv_text() {
    let global = help_global();
    let topic = generate_topic("csv", &[]);
    assert_eq!(global.matches(TITLE).count(), 1, "once in the global help");
    let body = topic.split("See also:").next().unwrap_or_default().trim_end();
    assert!(
        global.contains(body),
        "the topic's text is in the global help word for word"
    );
}

#[test]
fn the_footer_is_only_on_the_topic_page() {
    assert!(generate_topic("csv", &[]).contains("See also:"));
    let global = help_global();
    let csv_part = global.split(TITLE).nth(1).unwrap_or_default();
    let csv_part = csv_part.split("Structured View").next().unwrap_or_default();
    assert!(
        !csv_part.contains("See also:"),
        "no footer in the middle of the global help"
    );
}

#[test]
fn the_csv_help_names_every_key_and_the_query_commands() {
    let text = generate_topic("csv", &[]);
    for want in [
        "Sort column",
        "Filter column",
        "Clear all filters",
        "Add row",
        "Delete row",
        "Visual select",
        "Yank / paste",
        "Undo / redo",
        ":select QUERY",
        ":noselect",
        "Leading # lines",
        "Command mode",
    ] {
        assert!(text.contains(want), "{want} missing from the CSV help:\n{text}");
    }
}
