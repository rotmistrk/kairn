// Marker for mcp-lint: #[cfg(test)]
//! The registry: defaults are valid, binding is checked, settings apply.

use txv_core::command_registry;
use txv_core::keymap::KeySeq;

use super::*;

fn registered() -> BindingRegistry {
    txv_widgets::tiled_workspace::register_commands();
    crate::commands::register_commands();
    let (reg, errors) = default_registry();
    assert!(errors.is_empty(), "bad defaults: {errors:?}");
    reg
}

fn no_tcl(_: &str) -> bool {
    false
}

fn target(reg: &BindingRegistry, class: &str, keys: &str) -> Option<String> {
    let seq = KeySeq::parse(keys).unwrap_or_else(|e| panic!("{keys}: {e}"));
    let entry = reg.class(class).unwrap_or_else(|e| panic!("{e}"));
    entry
        .table()
        .entries()
        .find(|(s, _)| **s == seq)
        .map(|(_, t)| t.to_string())
}

#[test]
fn every_default_names_a_real_action() {
    let reg = registered();
    for class in reg.class_names() {
        let entry = reg.class(class).unwrap_or_else(|e| panic!("{e}"));
        for (keys, t) in entry.table().entries() {
            let BindTarget::Action { name, .. } = t else {
                panic!("{class} {keys}: default is not an action: {t}");
            };
            assert!(entry.actions().has(name), "{class} {keys}: no action '{name}'");
        }
    }
}

#[test]
fn numbered_global_defaults_carry_their_number() {
    let reg = registered();
    assert_eq!(target(&reg, GLOBAL, "F3").as_deref(), Some("focus-panel 1"));
    assert_eq!(target(&reg, GLOBAL, "M-9").as_deref(), Some("activate-tab 8"));
    assert!(command_registry::find("activate-tab").is_some());
}

#[test]
fn binding_resolves_like_mx_and_refuses_what_cannot_run() {
    let mut reg = registered();
    let ok = |r: Result<Option<BindTarget>, String>| r.unwrap_or_else(|e| panic!("{e}"));
    ok(reg.bind(&BindSpec::new("csv", "x", "sort"), &no_tcl));
    assert_eq!(target(&reg, "csv", "x").as_deref(), Some("sort"));
    ok(reg.bind(&BindSpec::new("global", "F9", "build"), &no_tcl));
    assert_eq!(target(&reg, GLOBAL, "F9").as_deref(), Some("build"));
    let errors = [
        BindSpec::new("nosuch", "x", "sort"),
        BindSpec::new("csv", "Hyper-x", "sort"),
        BindSpec::new("csv", "x", "no-such-action"),
        BindSpec::new("csv", "x", "sort 3"),
        BindSpec::new("global", "F9", "focus-panel left"),
        BindSpec::new("csv", "x", "my-proc").prefer_tcl(),
    ];
    for spec in errors {
        assert!(reg.bind(&spec, &no_tcl).is_err(), "{spec:?} should be refused");
    }
}

#[test]
fn tcl_targets_need_the_command_to_exist() {
    let mut reg = registered();
    let has_proc = |name: &str| name == "electric-pair";
    let spec = BindSpec::new("csv", "(", "electric-pair (");
    assert_eq!(reg.bind(&spec, &has_proc), Ok(None), "a proc is resolved like M-x");
    assert_eq!(target(&reg, "csv", "(").as_deref(), Some("electric-pair ("));
    let forced = BindSpec::new("csv", "s", "electric-pair").prefer_tcl();
    assert!(matches!(reg.bind(&forced, &has_proc), Ok(Some(_))));
    assert_eq!(target(&reg, "csv", "s").as_deref(), Some("-tcl electric-pair"));
}

#[test]
fn a_key_setting_moves_the_default_key() {
    let mut reg = registered();
    assert_eq!(apply_key_setting(&mut reg, "keys.help", "F10"), Ok(()));
    assert_eq!(target(&reg, GLOBAL, "F1"), None);
    assert_eq!(target(&reg, GLOBAL, "F10").as_deref(), Some("help"));
    assert_eq!(apply_key_setting(&mut reg, "keys.tree", "ctrl+F2"), Ok(()));
    assert_eq!(target(&reg, GLOBAL, "C-F2").as_deref(), Some("focus-panel 0"));
    assert_eq!(target(&reg, GLOBAL, "F3").as_deref(), Some("focus-panel 1"));
    assert_eq!(apply_key_setting(&mut reg, "keys.zoom", "F7"), Ok(()));
    let zoom = reg
        .class(GLOBAL)
        .ok()
        .and_then(|c| c.key_for("zoom"))
        .map(|k| k.to_string());
    assert_eq!(
        zoom.as_deref(),
        Some("F7"),
        "in F5's place, before M-/ (labels show it)"
    );
}

#[test]
fn the_subpanel_setting_moves_the_whole_menu() {
    let mut reg = registered();
    assert_eq!(apply_key_setting(&mut reg, "keys.subpanel_focus", "C-a"), Ok(()));
    assert_eq!(target(&reg, GLOBAL, "C-a s").as_deref(), Some("split-h"));
    assert_eq!(target(&reg, GLOBAL, "C-a =").as_deref(), Some("equalize"));
    assert_eq!(target(&reg, GLOBAL, "C-w s"), None);
}

#[test]
fn bad_key_settings_are_errors() {
    let mut reg = registered();
    assert!(apply_key_setting(&mut reg, "keys.help", "Hyper-F1").is_err());
    assert!(apply_key_setting(&mut reg, "keys.nosuch", "F1").is_err());
    assert_eq!(target(&reg, GLOBAL, "F1").as_deref(), Some("help"));
}

#[test]
fn a_body_of_several_commands_is_a_tcl_script() {
    let mut reg = registered();
    let has_set = |name: &str| name == "set";
    let body = "set sel [editor get-selection]\neditor replace-selection \"'$sel'\"";
    let spec = BindSpec::new(GLOBAL, "C-c q", body);
    assert_eq!(reg.bind(&spec, &has_set), Ok(None), "not the M-x :set");
    let bound = target(&reg, GLOBAL, "C-c q").unwrap_or_default();
    assert!(bound.starts_with("-tcl set sel"), "{bound}");
}
