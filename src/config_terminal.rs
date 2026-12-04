//! Config: terminal settings (`terminal.*`).

use rusticle::interpreter::Interpreter;
use txv_widgets::PageKeys;

use crate::settings::AppSettings;

/// Read the terminal settings set by the config script.
pub(crate) fn extract_terminal_settings(interp: &Interpreter, settings: &mut AppSettings) {
    if let Some(val) = interp.get_var("terminal.scrollback") {
        if let Ok(n) = val.as_int() {
            settings.scrollback_lines = n as u16;
        }
    }
    if let Some(val) = interp.get_var("terminal.cursor-area") {
        if let Ok(n) = val.as_int() {
            settings.cursor_area_lines = n as u16;
        }
    }
    if let Some(val) = interp.get_var("terminal.pageup") {
        match val.as_str().trim() {
            "app" => settings.terminal_page_keys = PageKeys::App,
            "scroll" => settings.terminal_page_keys = PageKeys::Scroll,
            other => log::warn!("config: terminal.pageup must be 'app' or 'scroll', got '{other}'; using the default"),
        }
    }
    if let Some(val) = interp.get_var("terminal.idle-timeout") {
        if let Ok(n) = val.as_int() {
            settings.terminal_idle_timeout = n as u64;
        }
    }
    if let Some(val) = interp.get_var("terminal.auto-close-on-exit") {
        settings.terminal_auto_close = val.as_str() == "true" || val.as_str() == "1";
    }
    if let Some(val) = interp.get_var("editor.close-on-delete") {
        settings.close_tab_on_delete = val.as_str() == "true" || val.as_str() == "1";
    }
}

#[cfg(test)]
#[path = "config_terminal_tests.rs"]
mod tests;
