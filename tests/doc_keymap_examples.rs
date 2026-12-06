// Marker for mcp-lint: #[cfg(test)]
//! Every documented Tcl example runs: each ```tcl block of the docs is
//! evaluated against the default bindings with no error, and the example
//! config files load as config files without an error.

use std::fs;
use std::path::Path;

use kairn::scripting::ScriptEngine;

/// The ```tcl blocks of `text`.
fn tcl_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        match (&mut current, line.trim_start()) {
            (None, l) if l.starts_with("```tcl") => current = Some(String::new()),
            (Some(block), l) if l.starts_with("```") => {
                blocks.push(block.clone());
                current = None;
            }
            (Some(block), _) => {
                block.push_str(line);
                block.push('\n');
            }
            (None, _) => {}
        }
    }
    blocks
}

fn engine() -> ScriptEngine {
    txv_widgets::tiled_workspace::register_commands();
    kairn::commands::register_commands();
    let mut engine = ScriptEngine::new(Some(kairn::mcp::permissions::new_permission_table()));
    engine.set_bindings(kairn::keymap::default_bindings());
    engine
}

fn check(doc: &str) {
    let text = fs::read_to_string(doc).unwrap_or_else(|e| panic!("{doc}: {e}"));
    let blocks = tcl_blocks(&text);
    assert!(blocks.len() >= 3, "{doc} has Tcl examples");
    let proc_re = regex::Regex::new(r"proc ([A-Za-z][\w-]*) \{\}").unwrap_or_else(|e| panic!("{e}"));
    for block in blocks {
        let mut engine = engine();
        if let Err(e) = engine.eval(&block) {
            panic!("{doc}: example fails: {e}\n{block}");
        }
        // A proc an example defines runs too (kairn calls build-command, ...).
        for name in proc_re.captures_iter(&block).filter_map(|c| c.get(1)) {
            if let Err(e) = engine.eval(name.as_str()) {
                panic!("{doc}: proc {} fails when run: {e}\n{block}", name.as_str());
            }
        }
    }
}

#[test]
fn the_tcl_reference_examples_run() {
    check("doc/tcl-reference.md");
}

#[test]
fn the_readme_examples_run() {
    check("README.md");
}

/// `path` loads as a config file (the way ~/.config/kairn/init.tcl does)
/// with no error, and its key settings (`keys.*`, `git.*`) apply.
fn loads_cleanly(path: &str) {
    let mut engine = engine();
    let (settings, errors) = kairn::config::load_config_into(&mut engine, Path::new(path));
    assert!(errors.is_empty(), "{path}: {errors:?}");
    let bindings = kairn::keymap::default_bindings();
    for (var, value) in settings.key_settings() {
        let applied = bindings.write(|reg| kairn::keymap::apply_key_setting(reg, var, value));
        assert_eq!(applied, Ok(Ok(())), "{path}: set {var} {value}");
    }
}

#[test]
fn the_example_config_loads_without_errors() {
    loads_cleanly("doc/example-init.tcl");
}

#[test]
fn the_project_config_and_prelude_load_without_errors() {
    loads_cleanly(".kairn/init.tcl");
    loads_cleanly(".kairn/prelude.tcl");
}
