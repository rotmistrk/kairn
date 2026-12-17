//! Configuration file loading from ~/.config/kairn/init.tcl via rusticle.

use std::path::Path;

use rusticle::interpreter::Interpreter;

use crate::config_autosave::extract_autosave_settings;
use crate::config_claude::extract_claude_settings;
use crate::config_limits::extract_limit_settings;
use crate::config_markdown::extract_markdown_settings;
use crate::config_terminal::extract_terminal_settings;
use crate::keymap::{default_bindings, setting_names};
use crate::scripting::ScriptEngine;
use crate::settings::{AppSettings, CursorStyle, KiroEvict, KiroRestore};

/// The user config (`$XDG_CONFIG_HOME/kairn/init.tcl`, or
/// `~/.config/kairn/init.tcl`), evaluated in `engine` (the application's
/// interpreter, so its procs, hooks and key bindings are the live ones).
/// Returns the settings and one "file:line: message" per failing command;
/// a bad command never stops the rest of the file or kairn.
pub fn load_user_config(engine: &mut ScriptEngine) -> (AppSettings, Vec<String>) {
    match config_file_path() {
        Some(path) => load_config_into(engine, &path),
        None => (AppSettings::default(), Vec::new()),
    }
}

/// Evaluate `path` in `engine` and read the settings it set.
pub fn load_config_into(engine: &mut ScriptEngine, path: &Path) -> (AppSettings, Vec<String>) {
    if !path.exists() {
        return (AppSettings::default(), Vec::new());
    }
    let errors = engine.load_file_reporting(path);
    (extract_settings(engine.interpreter()), errors)
}

/// Load configuration from a specific file path, in a fresh interpreter
/// with the default key bindings. Errors are logged.
pub fn load_config_from(path: &Path) -> AppSettings {
    let mut engine = ScriptEngine::new(None);
    engine.set_bindings(default_bindings());
    let (settings, errors) = load_config_into(&mut engine, path);
    for e in errors {
        log::warn!("config: {e}");
    }
    settings
}

/// Determine the config file path from XDG or fallback.
fn config_file_path() -> Option<std::path::PathBuf> {
    let config_dir = if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        std::path::PathBuf::from(xdg)
    } else {
        let home = std::env::var("HOME").ok()?;
        std::path::PathBuf::from(home).join(".config")
    };
    Some(config_dir.join("kairn").join("init.tcl"))
}

/// Read Tcl variables set by the script and map them to AppSettings.
pub(crate) fn extract_settings(interp: &Interpreter) -> AppSettings {
    let mut settings = AppSettings::default();
    extract_editor_settings(interp, &mut settings);
    extract_app_settings(interp, &mut settings);
    extract_key_settings(interp, &mut settings);
    extract_kiro_settings(interp, &mut settings);
    extract_limit_settings(interp, &mut settings);
    extract_autosave_settings(interp, &mut settings);
    extract_markdown_settings(interp, &mut settings);
    extract_claude_settings(interp, &mut settings);
    if let Some(val) = interp.get_var("clipboard.max_entries") {
        if let Ok(n) = val.as_int() {
            settings.clipboard_max = n as usize;
        }
    }
    settings
}

fn extract_editor_settings(interp: &Interpreter, settings: &mut AppSettings) {
    let d = &mut settings.editor_defaults;
    extract_bool(interp, "editor.wrap", &mut d.wrap);
    extract_bool(interp, "editor.list", &mut d.list);
    extract_bool(interp, "editor.number", &mut d.number);
    extract_bool(interp, "editor.rainbow", &mut d.rainbow);
    extract_bool(interp, "editor.guides", &mut d.guides);
    extract_bool(interp, "editor.gutter-signs", &mut d.gutter_signs);
    if let Some(val) = interp.get_var("editor.scrolloff") {
        if let Ok(n) = val.as_int() {
            d.scrolloff = n as usize;
        }
    }
    if let Some(val) = interp.get_var("tree.icons") {
        if let Ok(b) = val.as_bool() {
            settings.tree_icons = b;
        }
    }
    if let Some(val) = interp.get_var("editor.tabstop") {
        if let Ok(n) = val.as_int() {
            d.tabstop = n as u16;
        }
    }
    if let Some(val) = interp.get_var("editor.cursor_insert") {
        if let Some(s) = parse_cursor_style(&val.to_string()) {
            d.cursor_insert = s;
        }
    }
    if let Some(val) = interp.get_var("editor.cursor_normal") {
        if let Some(s) = parse_cursor_style(&val.to_string()) {
            d.cursor_normal = s;
        }
    }
    if let Some(val) = interp.get_var("editor.cursor_command") {
        if let Some(s) = parse_cursor_style(&val.to_string()) {
            d.cursor_command = s;
        }
    }
}

fn extract_bool(interp: &Interpreter, var: &str, target: &mut bool) {
    if let Some(val) = interp.get_var(var) {
        if let Ok(b) = val.as_bool() {
            *target = b;
        }
    }
}

fn extract_app_settings(interp: &Interpreter, settings: &mut AppSettings) {
    if let Some(val) = interp.get_var("clock.interval") {
        if let Ok(n) = val.as_int() {
            settings.clock_interval = n as u16;
        }
    }
    extract_terminal_settings(interp, settings);
    extract_layout_settings(interp, settings);
    if let Some(val) = interp.get_var("tabs.max") {
        if let Ok(n) = val.as_int() {
            settings.max_tabs = n as u16;
        }
    }
    if let Some(val) = interp.get_var("lsp.timeout") {
        if let Ok(n) = val.as_int() {
            settings.lsp_timeout = (n as u64).max(1);
        }
    }
    extract_theme_settings(interp, settings);
}

fn extract_layout_settings(interp: &Interpreter, settings: &mut AppSettings) {
    if let Some(val) = interp.get_var("layout.wide-threshold") {
        if let Ok(n) = val.as_int() {
            settings.layout_wide_threshold = n as u16;
        }
    }
    if let Some(val) = interp.get_var("layout.tall-threshold") {
        if let Ok(n) = val.as_int() {
            settings.layout_tall_threshold = n as u16;
        }
    }
}

fn extract_theme_settings(interp: &Interpreter, settings: &mut AppSettings) {
    if let Some(val) = interp.get_var("theme.mode") {
        let s = val.as_str();
        if s == "dark" || s == "light" || s == "auto" {
            settings.theme_mode = s.to_string();
        }
    }
    if let Some(val) = interp.get_var("theme.syntax_dark") {
        settings.theme_syntax_dark = val.as_str().to_string();
    }
    if let Some(val) = interp.get_var("theme.syntax_light") {
        settings.theme_syntax_light = val.as_str().to_string();
    }
    if let Some(val) = interp.get_var("theme.glyphs") {
        let s = val.as_str();
        if s == "ascii" || s == "utf" || s == "nerd" || s == "auto" {
            settings.theme_glyphs = s.to_string();
        }
    }
}

fn extract_kiro_settings(interp: &Interpreter, settings: &mut AppSettings) {
    if let Some(val) = interp.get_var("kiro.cmd") {
        if let Ok(items) = val.as_list() {
            let v: Vec<String> = items.iter().map(|i| i.as_str().to_string()).collect();
            if !v.is_empty() {
                settings.kiro.cmd = v;
            }
        }
    }
    if let Some(val) = interp.get_var("kiro.restore") {
        match KiroRestore::parse(&val.as_str()) {
            Some(mode) => settings.kiro.restore = mode,
            None => log::warn!(
                "config: kiro.restore must be ids, first or none, not {:?}",
                val.as_str()
            ),
        }
    }
    extract_kiro_history(interp, settings);
    if let Some(val) = interp.get_var("kiro.resume-first") {
        if let Ok(items) = val.as_list() {
            settings.kiro.resume_first = items.iter().map(|i| i.as_str().to_string()).collect();
        }
    }
    if let Some(val) = interp.get_var("kiro.resume-rest") {
        if let Ok(items) = val.as_list() {
            settings.kiro.resume_rest = items.iter().map(|i| i.as_str().to_string()).collect();
        }
    }
}

fn extract_kiro_history(interp: &Interpreter, settings: &mut AppSettings) {
    if let Some(val) = interp.get_var("kiro.history") {
        match val.as_str().parse::<usize>() {
            Ok(n) => settings.kiro.history = n,
            Err(_) => log::warn!("config: kiro.history must be a number, not {:?}", val.as_str()),
        }
    }
    if let Some(val) = interp.get_var("kiro.lazy-restore") {
        match val.as_str().as_ref() {
            "on" | "true" | "1" => settings.kiro.lazy_restore = true,
            "off" | "false" | "0" => settings.kiro.lazy_restore = false,
            other => log::warn!("config: kiro.lazy-restore must be on or off, not {other:?}"),
        }
    }
    if let Some(val) = interp.get_var("kiro.context") {
        match val.as_str().as_ref() {
            "on" | "true" | "1" => settings.kiro.context = true,
            "off" | "false" | "0" => settings.kiro.context = false,
            other => log::warn!("config: kiro.context must be on or off, not {other:?}"),
        }
    }
    if let Some(val) = interp.get_var("kiro.tab-status") {
        match val.as_str().as_ref() {
            "word" => settings.kiro.tab_status_words = true,
            "glyph" => settings.kiro.tab_status_words = false,
            other => log::warn!("config: kiro.tab-status must be word or glyph, not {other:?}"),
        }
    }
    if let Some(val) = interp.get_var("kiro.evict") {
        match KiroEvict::parse(&val.as_str()) {
            Some(mode) => settings.kiro.evict = mode,
            None => log::warn!("config: kiro.evict must be ask or close, not {:?}", val.as_str()),
        }
    }
}

fn extract_key_settings(interp: &Interpreter, settings: &mut AppSettings) {
    // `keys.*` and `git.*` are bindings, applied (and checked) with them.
    for var in setting_names() {
        if let Some(val) = interp.get_var(var) {
            settings.key_settings.push((var.to_string(), val.as_str().into_owned()));
        }
    }
}

fn parse_cursor_style(s: &str) -> Option<CursorStyle> {
    match s.to_lowercase().as_str() {
        "bar" => Some(CursorStyle::Bar),
        "block" => Some(CursorStyle::Block),
        "underline" => Some(CursorStyle::Underline),
        "software" | "none" => Some(CursorStyle::Software),
        _ => None,
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
