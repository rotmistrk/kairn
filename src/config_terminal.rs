//! Config: terminal settings (`terminal.*`).

use crate::iterm_mode::ItermMode;
use rusticle::interpreter::Interpreter;
use txv_widgets::PageKeys;

use crate::settings::{AltScreenSettings, AppSettings};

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
    settings.alt_screen = AltScreenSettings::new(
        flag(interp, "terminal.alt-screen", settings.alt_screen.shell()),
        flag(interp, "kiro.alt-screen", settings.alt_screen.kiro()),
        flag(interp, "run.alt-screen", settings.alt_screen.run()),
    );
    if let Some(val) = interp.get_var("terminal.idle-timeout") {
        if let Ok(n) = val.as_int() {
            settings.terminal_idle_timeout = n as u64;
        }
    }
    if let Some(val) = interp.get_var("terminal.auto-close-on-exit") {
        settings.terminal_auto_close = val.as_str() == "true" || val.as_str() == "1";
    }
    extract_iterm2(interp, settings);
    if let Some(val) = interp.get_var("editor.close-on-delete") {
        settings.close_tab_on_delete = val.as_str() == "true" || val.as_str() == "1";
    }
}

/// `terminal.iterm2`: report to iTerm2 (auto, on, off).
fn extract_iterm2(interp: &Interpreter, settings: &mut AppSettings) {
    if let Some(val) = interp.get_var("terminal.iterm2") {
        match ItermMode::parse(&val.as_str()) {
            Some(mode) => settings.iterm2 = mode,
            None => log::warn!(
                "config: terminal.iterm2 must be auto, on or off, not {:?}",
                val.as_str()
            ),
        }
    }
}

/// The on/off value of `var`, or `current` when it is unset or not a
/// boolean (reported at WARN).
fn flag(interp: &Interpreter, var: &str, current: bool) -> bool {
    let Some(val) = interp.get_var(var) else {
        return current;
    };
    match val.as_bool() {
        Ok(b) => b,
        Err(_) => {
            log::warn!(
                "config: {var} must be on or off, got '{}'; using the default",
                val.as_str()
            );
            current
        }
    }
}

#[cfg(test)]
#[path = "config_terminal_tests.rs"]
mod tests;
