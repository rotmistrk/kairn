// Marker for mcp-lint: #[cfg(test)]
//! The registry: defaults are valid, binding is checked, settings apply.

use txv_core::command_registry;
use txv_core::keymap::{KeySeq, Lookup};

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

/// Default view keys whose first key is a global key (they never run).
fn shadowed_defaults(reg: &BindingRegistry) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(global) = reg.class(GLOBAL) else {
        return found;
    };
    for class in reg.class_names().into_iter().filter(|c| *c != GLOBAL) {
        let Ok(entry) = reg.class(class) else {
            continue;
        };
        for (seq, target) in entry.table().entries() {
            let first = seq.keys().first().copied();
            let shadowed = first.is_some_and(|k| !matches!(global.table().lookup(&[k]), Lookup::None));
            if shadowed && !entry.is_local(seq) {
                found.push(format!("{class} {seq} {target}"));
            }
        }
    }
    found
}

/// Defaults that never run because a global key takes them first. They
/// were dead before bindings were data too; listed here until decided, so
/// a new one fails this test. (A local key, like insert-mode C-p, runs
/// before the global one and is not listed.)
const KNOWN_SHADOWED: &[&str] = &["todo C-l encrypt", "editor.normal C-d half-page-down"];

#[test]
fn no_new_default_key_is_shadowed_by_a_global_key() {
    let reg = registered();
    assert_eq!(shadowed_defaults(&reg), KNOWN_SHADOWED);
}

#[test]
fn binding_a_shadowed_key_warns_and_a_free_key_does_not() {
    let mut reg = registered();
    let spec = BindSpec::new("tree", "C-q", "collapse");
    assert!(reg.bind(&spec, &no_tcl).is_ok());
    let warnings = reg.take_warnings();
    assert!(
        warnings.iter().any(|w| w.contains("C-q is a global key (quit)")),
        "{warnings:?}"
    );
    assert!(reg.bind(&BindSpec::new("tree", "x", "collapse"), &no_tcl).is_ok());
    assert!(reg.take_warnings().is_empty());
}

#[test]
fn labels_travel_with_bindings_and_go_with_them() {
    let mut reg = registered();
    let spec = BindSpec::new(GLOBAL, "F9", "build").with_label("~%k~:Build");
    assert!(reg.bind(&spec, &no_tcl).is_ok());
    let f9 = KeySeq::parse("F9").unwrap_or_else(|e| panic!("{e}"));
    let label = |reg: &BindingRegistry| reg.class(GLOBAL).ok().and_then(|c| c.label(&f9).map(str::to_string));
    assert_eq!(label(&reg).as_deref(), Some("~%k~:Build"));
    assert!(reg.bind(&BindSpec::new(GLOBAL, "F9", "test"), &no_tcl).is_ok());
    assert_eq!(label(&reg), None, "rebinding without -label drops it");
    assert!(reg.bind(&spec, &no_tcl).is_ok());
    assert!(reg.unbind(GLOBAL, "F9").is_ok());
    assert_eq!(label(&reg), None, "unbinding drops it");
}

#[test]
fn prefixes_are_declared_once_per_id_and_only_where_bindings_start() {
    let mut reg = registered();
    let win = || PrefixOptions {
        id: Some(String::from("win")),
        label: Some(String::from("~%k~…")),
        short: None,
        priority: Some(8),
    };
    assert_eq!(reg.declare_prefix(GLOBAL, "C-w", win()), Ok(()));
    assert_eq!(reg.declare_prefix(GLOBAL, "C-w", win()), Ok(()), "redeclaring is fine");
    let (class, decl) = reg.prefix_by_id("win").unwrap_or_else(|| panic!("declared"));
    assert_eq!((class, decl.priority(), decl.label()), (GLOBAL, 8, "~%k~…"));
    assert!(reg.declare_prefix("tree", "M-f", win()).is_err(), "id taken");
    let err = reg.declare_prefix(GLOBAL, "C-y", PrefixOptions::default());
    assert!(err.is_err_and(|e| e.contains("no binding of 'global' starts with 'C-y'")));
}
