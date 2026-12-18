//! Config: Markdown settings (`md.tables`, `md.table-min-col`).

use rusticle::interpreter::Interpreter;

use crate::settings::AppSettings;

/// Read the Markdown settings set by the config script. A bad value is
/// reported (logged at WARN) and the default stays.
pub(crate) fn extract_markdown_settings(interp: &Interpreter, settings: &mut AppSettings) {
    let editor = settings.editor_defaults_mut();
    if let Some(val) = interp.get_var("md.tables") {
        match val.as_str().trim() {
            "rendered" => editor.set_md_tables(true),
            "raw" => editor.set_md_tables(false),
            other => log::warn!("config: md.tables must be 'rendered' or 'raw', got '{other}'; using the default"),
        }
    }
    if let Some(val) = interp.get_var("md.diagrams") {
        match val.as_str().trim() {
            "rendered" => editor.set_md_diagrams(true),
            "raw" => editor.set_md_diagrams(false),
            other => log::warn!("config: md.diagrams must be 'rendered' or 'raw', got '{other}'; using the default"),
        }
    }
    if let Some(val) = interp.get_var("md.table-min-col") {
        match val
            .as_int()
            .ok()
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| *n >= 3)
        {
            Some(n) => editor.set_md_table_min_col(n),
            None => log::warn!(
                "config: md.table-min-col must be an integer of at least 3, got '{}'",
                val.as_str()
            ),
        }
    }
}

#[cfg(test)]
#[path = "config_markdown_tests.rs"]
mod tests;
