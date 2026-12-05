// Marker for mcp-lint: #[cfg(test)]
//! Terminal settings: what PgUp/PgDn do outside scroll mode, and the key
//! that toggles scroll mode.

use std::fs;

use txv_widgets::PageKeys;

use crate::config::load_config_from;
use crate::settings::AppSettings;

fn load(script: &str) -> AppSettings {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let path = dir.path().join("init.tcl");
    fs::write(&path, script).unwrap_or_else(|e| panic!("write: {e}"));
    load_config_from(&path)
}

#[test]
fn page_keys_go_to_the_program_by_default_and_scroll_when_set() {
    assert_eq!(load("set editor.wrap false\n").terminal_page_keys(), PageKeys::App);
    assert_eq!(
        load("set terminal.pageup scroll\n").terminal_page_keys(),
        PageKeys::Scroll
    );
    assert_eq!(load("set terminal.pageup app\n").terminal_page_keys(), PageKeys::App);
}

#[test]
fn a_bad_pageup_value_keeps_the_default() {
    assert_eq!(
        load("set terminal.pageup sideways\n").terminal_page_keys(),
        PageKeys::App
    );
}

#[test]
fn key_settings_are_kept_as_given_for_the_bindings() {
    assert!(load("set editor.wrap false\n").key_settings().is_empty());
    let set = load("set keys.scroll \"Ctrl-Alt-Up\"\nset keys.peek \"Ctrl-o\"\n");
    assert_eq!(
        set.key_settings(),
        [
            (String::from("keys.scroll"), String::from("Ctrl-Alt-Up")),
            (String::from("keys.peek"), String::from("Ctrl-o")),
        ]
    );
}

#[test]
fn the_alt_screen_is_on_for_every_kind_of_tab_unless_turned_off() {
    use crate::settings::AltScreenSettings;
    assert_eq!(
        load("set editor.wrap false\n").alt_screen(),
        AltScreenSettings::new(true, true, true)
    );
    let s = load("set terminal.alt-screen off\nset kiro.alt-screen false\nset run.alt-screen on\n");
    assert_eq!(s.alt_screen(), AltScreenSettings::new(false, false, true));
    let bad = load("set kiro.alt-screen sometimes\n");
    assert!(bad.alt_screen().kiro(), "a bad value keeps the default");
}
